<?php

namespace Negahi\Payamak\Exceptions;

/** A provider didn't answer status(), credit(), or received(). Nothing was sent, and it is safe to ask again. */
final class RequestFailed extends PayamakException
{
    public function __construct(
        public readonly string $provider,
        /** What the provider answered, or why it couldn't be reached. */
        public readonly string $reason,
    ) {
        parent::__construct("$provider: $reason");
    }
}
