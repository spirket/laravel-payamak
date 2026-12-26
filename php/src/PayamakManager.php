<?php

namespace Negahi\Payamak;

use Closure;
use Illuminate\Contracts\Foundation\Application;
use Illuminate\Http\Client\Factory;
use Illuminate\Support\Facades\DB;
use Negahi\Payamak\Contracts\Provider;
use Negahi\Payamak\Events\MessageFailed;
use Negahi\Payamak\Events\MessageSent;
use Negahi\Payamak\Exceptions\InvalidMessage;
use Negahi\Payamak\Exceptions\InvalidSettings;
use Negahi\Payamak\Exceptions\SendFailed;
use Negahi\Payamak\Exceptions\SendUnconfirmed;
use Negahi\Payamak\Testing\PayamakFake;
use Throwable;

/** Sends the application's messages. Use it through the Payamak facade. */
final class PayamakManager
{
    public const TABLE = 'payamak_messages';

    /** @var array<string, Closure(Application): Provider> */
    private array $custom = [];

    private ?PayamakFake $fake = null;

    public function __construct(private readonly Application $app) {}

    /** Starts a message to an Iranian mobile number. It can have Persian digits, spaces, and +98. */
    public function to(string $number): PendingMessage
    {
        return new PendingMessage($this, $number);
    }

    /**
     * Adds your own provider. Failover, templates, and tests treat it like the included ones.
     *
     * @param  Closure(Application): Provider  $make
     */
    public function extend(string $name, Closure $make): self
    {
        if ($name === '' || $name === Settings::FAKE || isset(Settings::PROVIDERS[$name])) {
            throw new InvalidSettings("Your own provider can't have the name \"$name\".");
        }
        $this->custom[$name] = $make;

        return $this;
    }

    /** Records messages in a test, in place of sending them. */
    public function fake(): PayamakFake
    {
        return $this->fake = new PayamakFake;
    }

    /**
     * @internal Use to().
     *
     * @param  list<string>|null  $failover
     */
    public function deliver(string $number, Message $message, ?array $failover = null, ?bool $allowDuplicates = null, ?int $id = null): Receipt
    {
        $to = Number::normalize($number);
        $settings = new Settings((array) $this->app->make('config')->get('payamak'), array_keys($this->custom));
        // JavaScript and every provider can hold a number of this size.
        $id ??= random_int(1, 2 ** 53 - 1);
        $deliveries = $this->plan($settings, $to, $message, $failover ?? $settings->failover, $id);
        $allowDuplicates ??= $settings->allowDuplicates;

        $fake = $this->fake;
        if ($fake !== null) {
            return $this->run($deliveries, $allowDuplicates, static fn (string $name, Delivery $delivery): Result => $fake->answer($name, $delivery, $message));
        }

        try {
            $receipt = $this->run($deliveries, $allowDuplicates, fn (string $name, Delivery $delivery): Result => $this->provider($settings, $name)->send($delivery));
        } catch (SendFailed|SendUnconfirmed $e) {
            $this->record($settings, $to, $message, $e);
            throw $e;
        }
        $this->record($settings, $to, $message, $receipt);

        return $receipt;
    }

    /**
     * Lists the message's providers, each with its version of the message. It finds mistakes before any provider is asked,
     * so a wrong template doesn't wait for the day that failover is needed.
     *
     * @param  list<string>  $failover
     * @return non-empty-array<string, Delivery>
     */
    private function plan(Settings $settings, string $to, Message $message, array $failover, int $id): array
    {
        $first = $message->provider ?? $settings->provider;
        $names = array_values(array_unique($first === Settings::FAKE ? [$first] : [$first, ...$failover]));
        $versions = $settings->templates[$message->template] ?? null;

        $deliveries = [];
        foreach ($names as $i => $name) {
            $settings->checkProvider($name);
            if ($i > 0 && $name === Settings::FAKE) {
                throw new InvalidMessage("Failover can't use fake, because it sends nothing.");
            }
            if ($message->template === '') {
                $deliveries[$name] = new Delivery($id, $to, text: $message->text);

                continue;
            }
            if ($name === Settings::FAKE) {
                $version = ['id' => $message->template];
            } elseif (isset($versions[$name])) {
                $version = $versions[$name];
            } elseif ($versions === null && $i === 0) {
                $version = ['id' => $message->template];
                $settings->checkTemplate($message->template, $name, $version);
            } else {
                continue;
            }
            $deliveries[$name] = TemplateVersion::fill($version, $message->template, $name, $settings->isPositional($name), $message->vars, $id, $to);
        }
        if ($deliveries === []) {
            throw new InvalidMessage("The template \"$message->template\" has no version for ".implode(' or ', $names).'.');
        }

        return $deliveries;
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

    private function provider(Settings $settings, string $name): Provider
    {
        if (isset($this->custom[$name])) {
            return ($this->custom[$name])($this->app);
        }
        if ($name === Settings::FAKE) {
            return new Providers\Fake($this->app->make('log'), $settings->fakeResult);
        }
        $class = Settings::PROVIDERS[$name];

        return new $class($this->app->make(Factory::class), $settings->account($name), $settings->timeout);
    }

    /**
     * Stores the message and dispatches its event. The message is out by now, so a mistake here is only reported: an
     * exception would make the queue send the message again.
     */
    private function record(Settings $settings, string $to, Message $message, Receipt|SendFailed|SendUnconfirmed $result): void
    {
        if ($settings->store) {
            try {
                // With its own savepoint, so a mistake here doesn't break a transaction that the message is sent in.
                DB::transaction(static fn () => DB::table(self::TABLE)->insert([
                    'to' => $to,
                    'text' => $message->template === '' ? $message->text : null,
                    'template' => $message->template === '' ? null : $message->template,
                    'vars' => $message->vars === [] ? null : json_encode($message->vars, JSON_UNESCAPED_UNICODE | JSON_UNESCAPED_SLASHES),
                    'status' => match (true) {
                        $result instanceof Receipt => 'sent',
                        $result instanceof SendFailed => 'failed',
                        default => 'unconfirmed',
                    },
                    'provider' => $result instanceof Receipt ? $result->provider : null,
                    'provider_id' => $result instanceof Receipt ? $result->id : null,
                    'error' => $result instanceof Receipt ? null : $result->getMessage(),
                    'created_at' => now('UTC')->format('Y-m-d H:i:s'),
                ]));
            } catch (Throwable $e) {
                report(new InvalidSettings("A text message couldn't be stored in ".self::TABLE.'. Run the migrations, or set PAYAMAK_STORE=false.', 0, $e));
            }
        }

        try {
            event($result instanceof Receipt ? new MessageSent($to, $message, $result) : new MessageFailed($to, $message, $result));
        } catch (Throwable $e) {
            report($e);
        }
    }
}
