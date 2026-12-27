<?php

namespace Negahi\Payamak;

/** A message as one provider gets it. */
final class Delivery
{
    /** @param list<array{name: string, value: string}> $params */
    public function __construct(
        /** Stays the same when a queued notification is tried again. */
        public readonly int $id,
        /** The number, such as 09121234567. */
        public readonly string $to,
        /** The message's text. It is empty when the message has a template. */
        public readonly string $text = '',
        /** The template's own name or number at the provider. */
        public readonly string $template = '',
        /** The template's values, in order. */
        public readonly array $params = [],
        /** Whether this is a voice call. */
        public readonly bool $voice = false,
    ) {}

    /** @return list<string> */
    public function values(): array
    {
        return array_column($this->params, 'value');
    }
}
