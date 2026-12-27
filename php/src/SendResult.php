<?php

namespace Negahi\Payamak;

use Negahi\Payamak\Exceptions\SendFailed;
use Negahi\Payamak\Exceptions\SendUnconfirmed;

/** What became of a text for one of its numbers. */
final class SendResult
{
    public function __construct(
        /** The number, such as 09121234567. */
        public readonly string $to,
        /** It is null when the text wasn't sent. */
        public readonly ?Receipt $receipt,
        /** Why the text wasn't sent. It is null when it was. */
        public readonly SendFailed|SendUnconfirmed|null $error,
    ) {}
}
