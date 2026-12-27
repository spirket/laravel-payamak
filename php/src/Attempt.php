<?php

namespace Negahi\Payamak;

/** One provider's part in a message that failed. */
final class Attempt
{
    public function __construct(
        public readonly string $provider,
        /** What the provider answered, or why it couldn't be reached. */
        public readonly string $reason,
        /** The kind of failure, for your own text or alert. */
        public readonly Failure $failure,
    ) {}

    /** @param list<self> $attempts */
    public static function describe(array $attempts): string
    {
        return implode('; ', array_map(static fn (self $attempt): string => "$attempt->provider: $attempt->reason", $attempts));
    }
}
