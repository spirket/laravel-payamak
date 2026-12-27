<?php

namespace Negahi\Payamak;

use DateTimeImmutable;

/** A message that someone sent to your line. */
final class ReceivedMessage
{
    public function __construct(
        /** The number, such as 09121234567. A number that isn't a mobile's stays as the provider writes it. */
        public readonly string $from,
        public readonly string $text,
        /** Your line. */
        public readonly string $to = '',
        /** When the provider got it. It is null when the provider's time can't be read. */
        public readonly ?DateTimeImmutable $at = null,
        /** The provider's number for the message. It is empty when the provider gives none. */
        public readonly string $id = '',
    ) {}
}
