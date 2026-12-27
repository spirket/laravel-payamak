<?php

namespace Negahi\Payamak;

use DateTimeImmutable;
use Negahi\Payamak\Exceptions\InvalidMessage;

/**
 * Makes one provider's version of a template.
 *
 * @internal
 */
final class TemplateVersion
{
    /**
     * @param  array{id?: string|int, params?: list<string>, text?: string}  $version
     * @param  array<string, string>  $vars
     */
    public static function fill(array $version, string $name, string $provider, bool $positional, array $vars, int $id, string $to, bool $voice = false, ?DateTimeImmutable $at = null): Delivery
    {
        if (($version['text'] ?? '') !== '') {
            // In one pass, so a value with braces stays as it is.
            $text = preg_replace_callback(
                '/\{([^}]*)\}/',
                static fn (array $match): string => $vars[$match[1]] ?? throw self::missing($name, $match[1]),
                $version['text'],
            );

            return new Delivery($id, $to, text: (string) $text, voice: $voice, at: $at);
        }

        $items = $version['params'] ?? [];
        if ($items === []) {
            $items = array_map('strval', array_keys($vars));
            sort($items, SORT_STRING);
            if ($positional && count($items) > 1) {
                throw new InvalidMessage("The template \"$name\" has ".count($items)." variables, so list them in order in params for $provider.");
            }
        }
        $params = [];
        foreach ($items as $item) {
            [$label, $variable] = str_contains($item, '=') ? explode('=', $item, 2) : [$item, $item];
            $params[] = ['name' => $label, 'value' => $vars[$variable] ?? throw self::missing($name, $variable)];
        }

        return new Delivery($id, $to, template: (string) ($version['id'] ?? ''), params: $params, voice: $voice, at: $at);
    }

    private static function missing(string $name, string $variable): InvalidMessage
    {
        return new InvalidMessage("The template \"$name\" needs the variable \"$variable\".");
    }
}
