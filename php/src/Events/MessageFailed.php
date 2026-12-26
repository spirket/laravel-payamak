<?php

namespace Negahi\Payamak\Events;

use Negahi\Payamak\Exceptions\SendFailed;
use Negahi\Payamak\Exceptions\SendUnconfirmed;
use Negahi\Payamak\Message;

/** A message failed, or no provider confirmed it. */
final class MessageFailed
{
    public function __construct(
        /** The number, such as 09121234567. */
        public readonly string $to,
        public readonly Message $message,
        public readonly SendFailed|SendUnconfirmed $exception,
    ) {}
}
