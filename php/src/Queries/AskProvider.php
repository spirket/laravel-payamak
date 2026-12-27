<?php

namespace Negahi\Payamak\Queries;

use Illuminate\Contracts\Foundation\Application;
use Illuminate\Http\Client\Factory;
use Negahi\Payamak\Balance;
use Negahi\Payamak\DeliveryStatus;
use Negahi\Payamak\Exceptions\InvalidSettings;
use Negahi\Payamak\Exceptions\RequestFailed;
use Negahi\Payamak\Failure;
use Negahi\Payamak\ProviderCredit;
use Negahi\Payamak\Providers\HttpProvider;
use Negahi\Payamak\Receipt;
use Negahi\Payamak\ReceivedMessage;
use Negahi\Payamak\Result;
use Negahi\Payamak\Settings;
use Negahi\Payamak\Testing\PayamakFake;

/**
 * Asks one provider a question that sends nothing.
 *
 * @internal Use the Payamak facade.
 */
final class AskProvider
{
    public function __construct(
        private readonly Application $app,
        private readonly Settings $settings,
        private readonly ?PayamakFake $fake,
    ) {}

    public function status(Receipt $receipt): DeliveryStatus
    {
        $provider = $this->provider($receipt->provider);
        if ($provider === null) {
            return $this->fake?->status($receipt->provider) ?? DeliveryStatus::Delivered;
        }

        return self::answer($receipt->provider, 'delivery reports', $provider->status($receipt->id));
    }

    public function credit(string $name): Balance
    {
        $provider = $this->provider($name);
        if ($provider === null) {
            return $this->fake?->credit($name) ?? new Balance(0);
        }

        return self::answer($name, 'credit', $provider->credit());
    }

    /** @return list<ProviderCredit> */
    public function credits(bool $onlyLimited = false): array
    {
        $names = array_filter([
            $this->settings->provider,
            ...$this->settings->failover,
            ...array_filter(array_keys(Settings::PROVIDERS), fn (string $name): bool => $this->settings->account($name)['key'] !== ''),
        ], fn (string $name): bool => $name !== '' && $name !== Settings::FAKE && ! $this->settings->isDisabled($name)
            && (! $onlyLimited || $this->settings->lowCredit($name) > 0));

        return array_map(function (string $name): ProviderCredit {
            $limit = $this->settings->lowCredit($name);
            try {
                return new ProviderCredit($name, $this->credit($name), $limit);
            } catch (InvalidSettings|RequestFailed $e) {
                return new ProviderCredit($name, null, $limit, $e);
            }
        }, array_values(array_unique($names)));
    }

    /** @return list<ReceivedMessage> */
    public function received(string $name): array
    {
        $provider = $this->provider($name);
        if ($provider === null) {
            return $this->fake?->received($name) ?? [];
        }

        return self::answer($name, 'received messages', $provider->received());
    }

    /** Finds the provider. It is null when a fake answers. */
    private function provider(string $name): ?HttpProvider
    {
        $this->settings->checkProvider($name);
        if ($this->fake !== null || $name === Settings::FAKE) {
            return null;
        }
        $class = Settings::PROVIDERS[$name] ?? throw new InvalidSettings("This package can't ask your own provider \"$name\".");

        return new $class($this->app->make(Factory::class), $this->settings->account($name), $this->settings->timeout);
    }

    /**
     * @template T
     *
     * @param  T|Result|null  $answer
     * @return T
     */
    private static function answer(string $name, string $subject, mixed $answer): mixed
    {
        if ($answer === null) {
            throw new InvalidSettings("This package can't ask $name for $subject.");
        }
        if ($answer instanceof Result) {
            throw new RequestFailed($name, $answer->reason, $answer->failure ?? Failure::NoAnswer);
        }

        return $answer;
    }
}
