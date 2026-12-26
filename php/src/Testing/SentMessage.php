<?php

namespace Negahi\Payamak\Testing;

use Negahi\Payamak\Message;

/** A message that a provider of Payamak::fake() accepted. */
final class SentMessage
{
    public function __construct(
        public readonly string $provider,
        /** The number, such as 09121234567. */
        public readonly string $to,
        public readonly Message $message,
    ) {}
}
