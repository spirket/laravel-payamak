<?php

namespace Negahi\Payamak;

use Negahi\Payamak\Exceptions\InvalidSettings;
use Negahi\Payamak\Exceptions\RequestFailed;

/** What is left in your account at one provider. */
final class ProviderCredit
{
    public function __construct(
        /** The provider's name. */
        public readonly string $provider,
        /** It is null when there is an error. */
        public readonly ?Balance $balance,
        /** The account's low_credit. It is 0 without one. */
        public readonly int $limit,
        /** InvalidSettings when this package can't ask the provider for its credit, and RequestFailed when it didn't answer. */
        public readonly InvalidSettings|RequestFailed|null $error = null,
    ) {}

    /** Whether the credit has reached the limit. */
    public function isLow(): bool
    {
        return $this->balance !== null && $this->limit > 0 && $this->balance->amount <= $this->limit;
    }
}
