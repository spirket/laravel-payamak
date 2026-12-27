<?php

namespace Negahi\Payamak\Events;

use Negahi\Payamak\Attempt;
use Negahi\Payamak\Message;
use Negahi\Payamak\Receipt;

/** A provider accepted a message. */
final class MessageSent
{
    public function __construct(
        /** The number, such as 09121234567. */
        public readonly string $to,
        public readonly Message $message,
        public readonly Receipt $receipt,
        /** @var list<Attempt> The providers that failed before this one, in order. */
        public readonly array $attempts = [],
    ) {}
}
