<?php

namespace Negahi\Payamak\Exceptions;

use Negahi\Payamak\Attempt;

/** A provider may have sent the message, such as when its answer never came. Sending again could deliver it twice. */
final class SendUnconfirmed extends PayamakException
{
    /** @param list<Attempt> $attempts */
    public function __construct(
        /** Every provider that was tried, in order. */
        public readonly array $attempts,
    ) {
        parent::__construct('The text message may have been sent, but no provider confirmed it: '.Attempt::describe($attempts));
    }
}
