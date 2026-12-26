<?php

namespace Negahi\Payamak;

/** A provider's answer. */
final class Result
{
    private function __construct(
        public readonly Outcome $outcome,
        public readonly string $id = '',
        public readonly string $reason = '',
    ) {}

    /** The provider accepted the message, and this is its number for it. */
    public static function sent(string $id): self
    {
        return new self(Outcome::Sent, id: $id);
    }

    /** The provider certainly didn't send the message, so failover goes on. The reason goes to the log. */
    public static function rejected(string $reason): self
    {
        return new self(Outcome::Rejected, reason: $reason);
    }

    /** No provider should send the message, because the number is wrong or its owner blocked messages like this one. */
    public static function refused(string $reason): self
    {
        return new self(Outcome::Refused, reason: $reason);
    }

    /** The message may have been sent, such as when the answer never came. */
    public static function unknown(string $reason): self
    {
        return new self(Outcome::Unknown, reason: $reason);
    }
}
