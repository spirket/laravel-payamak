<?php

namespace Negahi\Payamak\Actions;

use Closure;
use DateTimeImmutable;
use Illuminate\Contracts\Foundation\Application;
use Illuminate\Http\Client\Factory;
use Negahi\Payamak\Attempt;
use Negahi\Payamak\Contracts\Caller;
use Negahi\Payamak\Contracts\Provider;
use Negahi\Payamak\Delivery;
use Negahi\Payamak\Exceptions\InvalidMessage;
use Negahi\Payamak\Exceptions\SendFailed;
use Negahi\Payamak\Exceptions\SendUnconfirmed;
use Negahi\Payamak\Message;
use Negahi\Payamak\Number;
use Negahi\Payamak\Outcome;
use Negahi\Payamak\Providers;
use Negahi\Payamak\Receipt;
use Negahi\Payamak\Result;
use Negahi\Payamak\Settings;
use Negahi\Payamak\TemplateVersion;
use Negahi\Payamak\Testing\PayamakFake;
use Throwable;

/**
 * Sends one message, through the next provider when one fails.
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
        if ($at !== null && $message->voice) {
            throw new InvalidMessage("A call can't wait for a time.");
        }
        if ($at !== null && $at->getTimestamp() <= time()) {
            throw new InvalidMessage('The time of the message is in the past.');
        }
        // JavaScript and every provider can hold a number of this size.
        $id ??= random_int(1, 2 ** 53 - 1);
        $deliveries = $this->plan($to, $message, $failover, $id, $at);

        $fake = $this->fake;
        if ($fake !== null) {
            return $this->run($deliveries, $allowDuplicates, static fn (string $name, Delivery $delivery): Result => $fake->answer($name, $delivery, $message));
        }

        $record = new RecordMessage($this->settings->store);
        try {
            $receipt = $this->run($deliveries, $allowDuplicates, function (string $name, Delivery $delivery): Result {
                $provider = $this->provider($name);

                return $delivery->voice && $provider instanceof Caller ? $provider->call($delivery) : $provider->send($delivery);
            });
        } catch (SendFailed|SendUnconfirmed $e) {
            $record->handle($to, $message, $e);
            throw $e;
        }
        $record->handle($to, $message, $receipt);

        return $receipt;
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
        $first = $message->provider ?? $this->settings->provider;
        $names = array_values(array_unique($first === Settings::FAKE ? [$first] : [$first, ...$failover]));
        $versions = $message->template === '' || $first === Settings::FAKE ? null : $this->versions($message->template);

        $deliveries = [];
        $cannot = [];
        foreach ($names as $i => $name) {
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
     * @param  Closure(string, Delivery): Result  $send
     */
    private function run(array $deliveries, bool $allowDuplicates, Closure $send): Receipt
    {
        $attempts = [];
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

            $attempts[] = new Attempt($name, $result->reason);
            $unconfirmed = $unconfirmed || $result->outcome === Outcome::Unknown;
            $goOn = $result->outcome === Outcome::Rejected || ($result->outcome === Outcome::Unknown && $allowDuplicates);
            if (! $goOn) {
                throw $unconfirmed ? new SendUnconfirmed($attempts) : new SendFailed($attempts, true);
            }
            if (isset($names[$i + 1])) {
                $this->app->make('log')->warning("A provider didn't send a text message, so the next one gets it.", [
                    'provider' => $name, 'reason' => $result->reason, 'next' => $names[$i + 1],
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
