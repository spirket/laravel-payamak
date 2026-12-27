<?php

namespace Negahi\Payamak\Testing;

use DateTimeImmutable;
use Negahi\Payamak\Message;

/** A message that a provider of Payamak::fake() accepted. */
final class SentMessage
{
    public function __construct(
        public readonly string $provider,
        /** The number, such as 09121234567. */
        public readonly string $to,
        public readonly Message $message,
        /** When the provider should send it. It is null for now. */
        public readonly ?DateTimeImmutable $at = null,
    ) {}
}
