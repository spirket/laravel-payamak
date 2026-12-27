<?php

namespace Negahi\Payamak;

/** What is left in an account. */
final class Balance
{
    public function __construct(
        /** A whole number, without the fraction that some providers give. Money is in rials. */
        public readonly int $amount,
        /** This is "rial", or "messages" for the providers that count those. It is empty when the provider's documentation doesn't say. */
        public readonly string $unit = '',
    ) {}
}
