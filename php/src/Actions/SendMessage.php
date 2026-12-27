<?php

namespace Negahi\Payamak\Actions;

use Closure;
use DateTimeImmutable;
use Generator;
use Illuminate\Contracts\Foundation\Application;
use Illuminate\Http\Client\Factory;
use Negahi\Payamak\Attempt;
use Negahi\Payamak\Contracts\Caller;
use Negahi\Payamak\Contracts\Provider;
use Negahi\Payamak\Delivery;
use Negahi\Payamak\Exceptions\InvalidMessage;
use Negahi\Payamak\Exceptions\InvalidSettings;
use Negahi\Payamak\Exceptions\SendFailed;
use Negahi\Payamak\Exceptions\SendUnconfirmed;
use Negahi\Payamak\Failure;
use Negahi\Payamak\Message;
use Negahi\Payamak\Number;
use Negahi\Payamak\Outcome;
use Negahi\Payamak\Providers;
use Negahi\Payamak\Providers\HttpProvider;
use Negahi\Payamak\Receipt;
use Negahi\Payamak\Result;
use Negahi\Payamak\SendResult;
use Negahi\Payamak\Settings;
use Negahi\Payamak\TemplateVersion;
use Negahi\Payamak\Testing\PayamakFake;
use Throwable;

/**
 * Sends a message, through the next provider when one fails.
 *
 * @internal Use the Payamak facade.
 */
final class SendMessage
{
    /**
     * @param  array<string, Closure(Application): Provider>  $custom  The application's own providers.
     * @param  (Closure(string): ?array<string, array{id?: string|int, params?: list<string>, text?: string}>)|null  $findTemplate
     */
    public function __construct(
        private readonly Application $app,
        private readonly Settings $settings,
        private readonly array $custom,
        private readonly ?PayamakFake $fake,
        private readonly ?Closure $findTemplate = null,
    ) {}

    /** @param list<string> $failover */
    public function handle(string $number, Message $message, array $failover, bool $allowDuplicates, ?int $id = null, ?DateTimeImmutable $at = null): Receipt
    {
        $to = Number::normalize($number);
        $deliveries = $this->plan($to, $message, $failover, $id ?? self::newId(), $at);

        $attempts = [];
        try {
            $receipt = $this->run($deliveries, $allowDuplicates, $attempts, function (string $name, Delivery $delivery) use ($message): Result {
                if ($this->fake !== null) {
                    return $this->fake->answer($name, $delivery, $message);
                }
                $provider = $this->provider($name);

                return $delivery->voice && $provider instanceof Caller ? $provider->call($delivery) : $provider->send($delivery);
            });
        } catch (SendFailed|SendUnconfirmed $e) {
            $this->record($to, $message, $e);
            throw $e;
        }
        $this->record($to, $message, $receipt, $attempts);

        return $receipt;
    }

    /**
     * Sends one text to many numbers. The next provider gets only the numbers that a provider didn't send to.
     *
     * @param  list<string>  $numbers
     * @param  list<string>  $failover
     * @param  int|null  $id  The first number's ID. The others count up from it.
     * @return list<SendResult>
     */
    public function handleEach(array $numbers, Message $message, array $failover, bool $allowDuplicates, ?int $id = null, ?DateTimeImmutable $at = null): array
    {
        if ($numbers === []) {
            throw new InvalidMessage('The text has no numbers to go to.');
        }
        $ids = [];
        foreach ($numbers as $i => $number) {
            try {
                $to = Number::normalize($number);
            } catch (InvalidMessage) {
                throw new InvalidMessage('Number '.($i + 1)." of the list isn't an Iranian mobile number.");
            }
            $ids[$to] ??= $id === null ? self::newId() : $id + count($ids);
        }
        $plan = $this->plan((string) array_key_first($ids), $message, $failover, 0, $at);

        $waiting = array_map(strval(...), array_keys($ids));
        /** @var array<string, Receipt|SendFailed|SendUnconfirmed> $done */
        $done = [];
        /** @var array<string, list<Attempt>> $attempts */
        $attempts = array_fill_keys($waiting, []);
        /** @var array<string, bool> $unconfirmed */
        $unconfirmed = [];
        $names = array_keys($plan);
        $recorder = $this->fake === null ? new RecordMessage($this->settings->store) : null;
        foreach ($names as $i => $name) {
            $next = [];
            foreach ($this->sendAll($name, $plan[$name], $message, $waiting, $ids) as $to => $result) {
                $to = (string) $to;
                if ($result->outcome === Outcome::Sent) {
                    $done[$to] = new Receipt($name, $result->id);
                    $recorder?->add($to, $message, $done[$to], $attempts[$to]);

                    continue;
                }
                $attempts[$to][] = self::attempt($name, $result);
                if ($result->outcome === Outcome::Unknown) {
                    $unconfirmed[$to] = true;
                }
                $goesOn = $result->outcome === Outcome::Rejected || ($result->outcome === Outcome::Unknown && $allowDuplicates);
                if ($goesOn) {
                    $next[] = $to;
                }
                if ($goesOn && isset($names[$i + 1])) {
                    continue;
                }
                $done[$to] = isset($unconfirmed[$to]) ? new SendUnconfirmed($attempts[$to]) : new SendFailed($attempts[$to], $result->outcome === Outcome::Refused);
                $recorder?->add($to, $message, $done[$to], $attempts[$to]);
            }
            $waiting = $next;
            if ($waiting === []) {
                break;
            }
            if (isset($names[$i + 1])) {
                $last = $attempts[$waiting[0]][count($attempts[$waiting[0]]) - 1];
                $this->app->make('log')->warning("A provider didn't send a text to some numbers, so the next one gets them.", [
                    'provider' => $name, 'reason' => $last->reason, 'failure' => $last->failure->value, 'numbers' => count($waiting), 'next' => $names[$i + 1],
                ]);
            }
        }

        $recorder?->finish();

        $results = [];
        foreach (array_keys($ids) as $to) {
            $result = $done[$to];
            $results[] = $result instanceof Receipt ? new SendResult((string) $to, $result, null) : new SendResult((string) $to, null, $result);
        }

        return $results;
    }

    /**
     * Sends the text through one provider, and gives each number's result as soon as it is there. When the provider itself
     * seems to be the problem, the rest of the numbers get a result without a request.
     *
     * @param  list<string>  $numbers
     * @param  array<string, int>  $ids
     * @return Generator<string, Result>
     */
    private function sendAll(string $name, Delivery $text, Message $message, array $numbers, array $ids): Generator
    {
        $provider = $this->fake === null ? $this->provider($name) : null;
        $size = $provider instanceof HttpProvider ? max($provider::AT_ONCE, 1) : 1;
        $streak = new Streak;
        for ($i = 0, $count = count($numbers); $i < $count; $i += $size) {
            $group = [$numbers[$i]];
            for ($j = $i + 1; $j < min($i + $size, $count); $j++) {
                $group[] = $numbers[$j];
            }
            $untried = $streak->untried();
            if ($untried !== null) {
                foreach ($group as $to) {
                    yield $to => $untried;
                }

                continue;
            }
            $deliveries = array_map(static fn (string $to): Delivery => new Delivery($ids[$to], $to, text: $text->text, at: $text->at), $group);
            try {
                $answers = match (true) {
                    $this->fake !== null => [$this->fake->answer($name, $deliveries[0], $message)],
                    $provider instanceof HttpProvider => $provider->sendMany($deliveries),
                    default => [$this->provider($name)->send($deliveries[0])],
                };
            } catch (Throwable $e) {
                $answers = array_map(static fn (): Result => Result::unknown($e->getMessage()), $group);
            }
            $streak->add($answers);
            foreach ($group as $j => $to) {
                yield $to => $answers[$j];
            }
        }
    }

    /** JavaScript and every provider can hold a number of this size. */
    private static function newId(): int
    {
        return random_int(1, 2 ** 53 - 1);
    }

    private static function attempt(string $provider, Result $result): Attempt
    {
        return new Attempt($provider, $result->reason, $result->failure ?? Failure::NoAnswer);
    }

    /** @param list<Attempt> $attempts */
    private function record(string $to, Message $message, Receipt|SendFailed|SendUnconfirmed $result, array $attempts = []): void
    {
        if ($this->fake === null) {
            $recorder = new RecordMessage($this->settings->store);
            $recorder->add($to, $message, $result, $attempts);
            $recorder->finish();
        }
    }

    /**
     * Lists the message's providers, each with its version of the message. It finds mistakes before any provider is asked,
     * so a wrong template doesn't wait for the day that failover is needed.
     *
     * @param  list<string>  $failover
     * @return non-empty-array<string, Delivery>
     */
    private function plan(string $to, Message $message, array $failover, int $id, ?DateTimeImmutable $at): array
    {
        if ($at !== null && $message->voice) {
            throw new InvalidMessage("A call can't wait for a time.");
        }
        if ($at !== null && $at->getTimestamp() <= time()) {
            throw new InvalidMessage('The time of the message is in the past.');
        }
        $first = $message->provider ?? $this->settings->provider;
        $names = match (true) {
            $first === Settings::FAKE => [$first],
            // An admin can turn off an account that the code names. The first one that is on then takes its place.
            $this->settings->isDisabled($first) => [$first, $this->settings->provider, ...$failover],
            default => [$first, ...$failover],
        };
        $names = array_values(array_unique($names));
        $on = array_filter($names, fn (string $name): bool => $name !== '' && ! $this->settings->isDisabled($name));
        if ($on === []) {
            throw new InvalidSettings('Every account that could send this message is disabled.');
        }
        $versions = $message->template === '' || $first === Settings::FAKE ? null : $this->versions($message->template);

        $deliveries = [];
        $cannot = [];
        foreach ($on as $i => $name) {
            $this->settings->checkProvider($name);
            if ($i > 0 && $name === Settings::FAKE) {
                throw new InvalidMessage("Failover can't use fake, because it sends nothing.");
            }
            $version = $versions[$name] ?? null;
            if ($message->template === '') {
                $delivery = new Delivery($id, $to, text: $message->text, voice: $message->voice, at: $at);
            } elseif ($version === null && ($versions !== null || $i > 0)) {
                continue;
            } else {
                $version ??= ['id' => $message->template];
                $this->settings->checkTemplate($message->template, $name, $version);
                $delivery = TemplateVersion::fill($version, $message->template, $name, $this->settings->isPositional($name), $message->vars, $id, $to, $message->voice, $at);
            }

            $reason = match (true) {
                $message->voice => $this->cannotCall($name, $delivery),
                $at !== null => $this->cannotWait($name, $delivery),
                default => null,
            };
            if ($reason === null) {
                $deliveries[$name] = $delivery;
            } else {
                $cannot[] = $reason;
            }
        }
        if ($deliveries === [] && $cannot !== []) {
            throw new InvalidMessage('No provider can '.($message->voice ? 'make this call' : 'send this message later').': '.implode('; ', $cannot).'.');
        }
        if ($deliveries === []) {
            throw new InvalidMessage("The template \"$message->template\" has no version for ".implode(' or ', $names).'.');
        }

        return $deliveries;
    }

    /**
     * Finds a template's versions. They are null when it isn't in the settings and the application didn't find it either.
     *
     * @return array<string, array{id?: string|int, params?: list<string>, text?: string}>|null
     */
    private function versions(string $name): ?array
    {
        $found = $this->findTemplate === null ? null : ($this->findTemplate)($name);

        return $found ?: $this->settings->templates[$name] ?? null;
    }

    /** Says why the provider can't keep this message until its time. */
    private function cannotWait(string $name, Delivery $delivery): ?string
    {
        return match (true) {
            $name === Settings::FAKE => null,
            isset($this->custom[$name]) => "$name can't send at a later time",
            default => (Settings::PROVIDERS[$name])::cannotWait($delivery),
        };
    }

    /** Says why the provider can't make this call. */
    private function cannotCall(string $name, Delivery $delivery): ?string
    {
        if ($name === Settings::FAKE) {
            return null;
        }
        if (isset($this->custom[$name])) {
            return $this->provider($name) instanceof Caller ? null : "$name has no voice calls";
        }

        return (Settings::PROVIDERS[$name])::cannotCall($delivery);
    }

    /**
     * Tries the providers in order until one accepts the message.
     *
     * @param  non-empty-array<string, Delivery>  $deliveries
     * @param  list<Attempt>  $attempts  Gets the providers that failed.
     * @param  Closure(string, Delivery): Result  $send
     */
    private function run(array $deliveries, bool $allowDuplicates, array &$attempts, Closure $send): Receipt
    {
        $unconfirmed = false;
        $names = array_keys($deliveries);
        foreach ($names as $i => $name) {
            try {
                $result = $send($name, $deliveries[$name]);
            } catch (Throwable $e) {
                $result = Result::unknown($e->getMessage());
            }
            if ($result->outcome === Outcome::Sent) {
                return new Receipt($name, $result->id);
            }

            $attempts[] = $attempt = self::attempt($name, $result);
            $unconfirmed = $unconfirmed || $result->outcome === Outcome::Unknown;
            $goOn = $result->outcome === Outcome::Rejected || ($result->outcome === Outcome::Unknown && $allowDuplicates);
            if (! $goOn) {
                throw $unconfirmed ? new SendUnconfirmed($attempts) : new SendFailed($attempts, true);
            }
            if (isset($names[$i + 1])) {
                $this->app->make('log')->warning("A provider didn't send a text message, so the next one gets it.", [
                    'provider' => $name, 'reason' => $attempt->reason, 'failure' => $attempt->failure->value, 'next' => $names[$i + 1],
                ]);
            }
        }

        throw $unconfirmed ? new SendUnconfirmed($attempts) : new SendFailed($attempts, false);
    }

    private function provider(string $name): Provider
    {
        if (isset($this->custom[$name])) {
            return ($this->custom[$name])($this->app);
        }
        if ($name === Settings::FAKE) {
            return new Providers\Fake($this->app->make('log'), $this->settings->fakeResult);
        }
        $class = Settings::PROVIDERS[$name];

        return new $class($this->app->make(Factory::class), $this->settings->account($name), $this->settings->timeout);
    }
}
