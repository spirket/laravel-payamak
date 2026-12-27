<?php

namespace Negahi\Payamak\Events;

use Negahi\Payamak\Balance;

/**
 * The credit of an account reached its limit. It comes once, and again only after the credit was above the limit in between.
 * Listen to it to send a notification of your own.
 */
final class CreditLow
{
    public function __construct(
        /** The provider's name. */
        public readonly string $provider,
        public readonly Balance $balance,
        /** The account's low_credit. */
        public readonly int $limit,
    ) {}
}
