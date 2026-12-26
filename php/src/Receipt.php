<?php

namespace Negahi\Payamak;

/** Says who sent a message. */
final class Receipt
{
    public function __construct(
        public readonly string $provider,
        /** The provider's number for the message, for support or for its delivery reports. */
        public readonly string $id,
    ) {}
}
