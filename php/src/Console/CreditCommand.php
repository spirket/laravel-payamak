<?php

namespace Negahi\Payamak\Console;

use Illuminate\Console\Command;
use Negahi\Payamak\PayamakManager;
use Negahi\Payamak\ProviderCredit;

/** @internal The schedule runs it with --alert. */
final class CreditCommand extends Command
{
    protected $signature = 'payamak:credit {--alert : Check only the accounts with a low_credit, and send the alerts}';

    protected $description = 'Show the credit of your text message providers';

    public function handle(PayamakManager $payamak): int
    {
        $alert = (bool) $this->option('alert');
        $credits = $alert ? $payamak->alertLowCredit() : $payamak->credits();
        if ($credits === []) {
            $this->info($alert ? 'No text message provider has a low_credit in the settings.' : 'No text message provider has an account in the settings.');

            return self::SUCCESS;
        }

        $this->table(['Provider', 'Credit', 'Alert at', 'Status'], array_map(static fn (ProviderCredit $credit): array => [
            $credit->provider,
            $credit->balance === null ? '' : trim($credit->balance->amount.' '.$credit->balance->unit),
            $credit->limit ?: '',
            $credit->error?->getMessage() ?? ($credit->isLow() ? 'Low' : 'OK'),
        ], $credits));

        return self::SUCCESS;
    }
}
