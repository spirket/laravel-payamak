<?php

namespace Negahi\Payamak\Exceptions;

use Negahi\Payamak\Attempt;

/** No provider sent the message. It is safe to try again. */
final class SendFailed extends PayamakException
{
    /** @param list<Attempt> $attempts */
    public function __construct(
        /** Every provider that was tried, in order. */
        public readonly array $attempts,
        /** Whether the number is the problem: it doesn't exist, or its owner blocked messages like this one. */
        public readonly bool $recipient,
    ) {
        parent::__construct("The text message wasn't sent: ".Attempt::describe($attempts));
    }
}
