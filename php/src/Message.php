<?php

namespace Negahi\Payamak;

use Negahi\Payamak\Exceptions\InvalidMessage;

/** A text or a template. A notification returns one from toPayamak(). */
final class Message
{
    /** @param array<string, string> $vars */
    private function __construct(
        public readonly string $text,
        public readonly string $template,
        public readonly array $vars,
        /** The first provider to try, in place of the default one. */
        public readonly ?string $provider = null,
    ) {}

    public static function text(string $text): self
    {
        if (trim($text) === '') {
            throw new InvalidMessage('The text message has no text.');
        }

        return new self($text, '', []);
    }

    /**
     * A template in config/payamak.php.
     *
     * @param  array<string, string|int>  $vars
     */
    public static function template(string $name, array $vars = []): self
    {
        if ($name === '') {
            throw new InvalidMessage('The text message has a template without a name.');
        }

        return new self('', $name, array_map('strval', $vars));
    }

    public function via(string $provider): self
    {
        return new self($this->text, $this->template, $this->vars, $provider);
    }
}
