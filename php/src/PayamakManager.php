<?php

namespace Negahi\Payamak;

use Closure;
use Illuminate\Contracts\Foundation\Application;
use Negahi\Payamak\Actions\SendMessage;
use Negahi\Payamak\Contracts\Provider;
use Negahi\Payamak\Exceptions\InvalidSettings;
use Negahi\Payamak\Testing\PayamakFake;

/** Sends the application's messages. Use it through the Payamak facade. */
final class PayamakManager
{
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
        $settings = new Settings((array) $this->app->make('config')->get('payamak'), array_keys($this->custom));

        return (new SendMessage($this->app, $settings, $this->custom, $this->fake))
            ->handle($number, $message, $failover ?? $settings->failover, $allowDuplicates ?? $settings->allowDuplicates, $id);
    }
}
