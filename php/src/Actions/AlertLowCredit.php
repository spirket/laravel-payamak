<?php

namespace Negahi\Payamak\Actions;

use Illuminate\Contracts\Foundation\Application;
use Negahi\Payamak\Events\CreditLow;
use Negahi\Payamak\Exceptions\PayamakException;
use Negahi\Payamak\Exceptions\RequestFailed;
use Negahi\Payamak\Exceptions\SendFailed;
use Negahi\Payamak\PayamakManager;
use Negahi\Payamak\ProviderCredit;
use Negahi\Payamak\SendResult;
use Negahi\Payamak\Settings;
use Throwable;

/**
 * Tells about the accounts whose credit has become low since the last check.
 *
 * @internal
 */
final class AlertLowCredit
{
    /** How long an account stays marked as low. The mark goes away earlier when the credit is above the limit again. */
    private const LASTS = 365 * 24 * 60 * 60;

    private const UNITS = ['rial' => 'ریال', 'messages' => 'پیامک'];

    public function __construct(
        private readonly Application $app,
        private readonly Settings $settings,
        private readonly PayamakManager $payamak,
    ) {}

    /** @param list<ProviderCredit> $credits */
    public function handle(array $credits): void
    {
        $log = $this->app->make('log');
        $cache = $this->app->make('cache');
        foreach ($credits as $credit) {
            if ($credit->limit === 0) {
                continue;
            }
            if ($credit->balance === null) {
                $log->warning("A text message provider's credit couldn't be checked.", ['provider' => $credit->provider, 'error' => $credit->error?->getMessage(), 'failure' => $credit->error instanceof RequestFailed ? $credit->error->failure->value : null]);

                continue;
            }
            $key = "payamak:low-credit:$credit->provider";
            // Marks an alert whose text no number got yet, so the next check tries it again.
            $unsent = "payamak:low-credit-unsent:$credit->provider";
            if (! $credit->isLow()) {
                $cache->forget($key);
                $cache->forget($unsent);

                continue;
            }
            if ($cache->add($key, true, self::LASTS)) {
                $cache->put($unsent, true, self::LASTS);
                if ($this->settings->lowCreditLog) {
                    $log->warning("A text message provider's credit is low.", [
                        'provider' => $credit->provider, 'credit' => $credit->balance->amount, 'unit' => $credit->balance->unit, 'limit' => $credit->limit,
                    ]);
                }
                try {
                    event(new CreditLow($credit->provider, $credit->balance, $credit->limit));
                } catch (Throwable $e) {
                    report($e);
                }
            }
            if (! $cache->has($unsent)) {
                continue;
            }
            $left = trim($credit->balance->amount.' '.(self::UNITS[$credit->balance->unit] ?? ''));
            if ($this->settings->lowCreditNumbers === [] || $this->text($credit->provider, $left)) {
                $cache->forget($unsent);
            }
        }
    }

    /** Says whether a number got the text, or may have got it. */
    private function text(string $provider, string $left): bool
    {
        $results = [];
        try {
            $results = $this->payamak->to(...$this->settings->lowCreditNumbers)->sendEach("اعتبار پنل پیامک $provider کم شده است: $left");
            $errors = array_filter(array_map(static fn ($result): ?string => $result->error?->getMessage(), $results));
        } catch (PayamakException $e) {
            $errors = [$e->getMessage()];
        }
        if ($errors !== []) {
            $this->app->make('log')->warning("The text message about low credit wasn't sent to every number.", ['provider' => $provider, 'errors' => array_values($errors)]);
        }

        return array_filter($results, static fn (SendResult $result): bool => ! $result->error instanceof SendFailed) !== [];
    }
}
