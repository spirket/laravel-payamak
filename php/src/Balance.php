<?php

namespace Negahi\Payamak;

/** What is left in an account. */
final class Balance
{
    public function __construct(
        public readonly float $amount,
        /** This is "rial", "toman", or "messages". It is empty when the provider's documentation doesn't say. */
        public readonly string $unit = '',
    ) {}
}
