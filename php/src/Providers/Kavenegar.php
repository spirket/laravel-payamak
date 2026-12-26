<?php

namespace Negahi\Payamak\Providers;

use Negahi\Payamak\Delivery;
use Negahi\Payamak\Result;

/**
 * @internal
 *
 * @see https://kavenegar.com/rest.html
 */
class Kavenegar extends HttpProvider
{
    public const NAME = 'kavenegar';

    public const URL = 'https://api.kavenegar.com/v1';

    public const NEEDS_SENDER = false;

    public const POSITIONAL = true;

    /**
     * A template's values, and how many spaces the provider takes in each.
     *
     * @var array<string, int>
     */
    protected const SPACES = ['token' => 0, 'token2' => 0, 'token3' => 0, 'token10' => 5, 'token20' => 8];

    protected function text(Delivery $delivery): Result
    {
        $form = ['receptor' => $delivery->to, 'message' => $delivery->text, 'localid' => (string) $delivery->id];
        if ($this->account['sender'] !== '') {
            $form['sender'] = $this->account['sender'];
        }

        return $this->call('/sms/send.json', $form);
    }

    protected function template(Delivery $delivery): Result
    {
        $form = ['receptor' => $delivery->to, 'template' => $delivery->template];
        foreach ($delivery->params as $i => $param) {
            $name = $param['name'];
            if (! isset(static::SPACES[$name])) {
                if ($i > 2) {
                    return Result::rejected("the template's values after the third need the names token10 and token20");
                }
                $name = array_keys(static::SPACES)[$i];
            }
            $form[$name] = self::value($param['value'], static::SPACES[$name]);
        }

        return $this->call('/verify/lookup.json', $form);
    }

    /**
     * Puts no-break spaces in a value with more spaces than the provider takes. They look the same on a phone, and with
     * normal ones the message is sure to be refused.
     */
    private static function value(string $value, int $spaces): string
    {
        $words = preg_split('/\s+/u', $value, -1, PREG_SPLIT_NO_EMPTY) ?: [];

        return implode(count($words) - 1 > $spaces ? "\u{a0}" : ' ', $words);
    }

    /** Kavenegar doesn't send a localid twice. It returns the first message. */
    protected function confirm(Delivery $delivery): Result
    {
        return $delivery->template === '' ? self::repeated($this->text($delivery)) : Result::unknown('');
    }

    /** @param array<string, string> $form */
    protected function call(string $path, array $form): Result
    {
        return $this->read($this->post('/'.rawurlencode($this->account['key']).$path, $form, form: true));
    }

    /** @param array{int, array<mixed>}|Result $answer */
    final protected function read(array|Result $answer): Result
    {
        if ($answer instanceof Result) {
            return $answer;
        }
        [$status, $body] = $answer;
        $code = $body['return']['status'] ?? null;
        if (! is_int($code)) {
            return self::fromStatus($status);
        }

        $reason = self::answered($body['return']['message'] ?? '', $code);
        if ($code !== 200) {
            return match (true) {
                $code === 411 => Result::refused($reason),
                $code === 431 => Result::rejected(self::answered('a value of the template has a space, a line break, or an underscore. A value with spaces needs %token10 or %token20 in the template', 431)),
                $code >= 500 => Result::unknown($reason),
                default => Result::rejected($reason),
            };
        }

        $entry = $body['entries'][0] ?? [];
        $id = self::scalar($entry['messageid'] ?? null);
        if ($id === '') {
            return self::fromStatus($status);
        }
        $code = (int) ($entry['status'] ?? 0);
        $reason = self::answered($entry['statustext'] ?? '', $code);

        if ($id === '0') {
            return Result::refused($reason);
        }

        return match ($code) {
            6, 11, 13, 100 => Result::rejected($reason),
            14 => Result::refused($reason),
            default => Result::sent($id),
        };
    }
}
