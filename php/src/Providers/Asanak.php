<?php

namespace Negahi\Payamak\Providers;

use Negahi\Payamak\Delivery;
use Negahi\Payamak\Result;

/**
 * @internal
 *
 * @see https://asanak.com/api-docs
 */
final class Asanak extends HttpProvider
{
    public const NAME = 'asanak';

    public const URL = 'https://sms.asanak.ir/webservice/v2rest';

    public const KEY = 'PASSWORD';

    public const USERNAME = true;

    public const NUMERIC_TEMPLATES = true;

    protected function text(Delivery $delivery): Result
    {
        return $this->call('/sendsms', [
            'source' => $this->account['sender'],
            'destination' => $delivery->to,
            'message' => $delivery->text,
        ]);
    }

    protected function template(Delivery $delivery): Result
    {
        return $this->call('/template', [
            'template_id' => (int) $delivery->template,
            'destination' => $delivery->to,
            'parameters' => self::named($delivery),
        ]);
    }

    /** @param array<string, mixed> $body */
    private function call(string $path, array $body): Result
    {
        $answer = $this->post($path, ['username' => $this->account['username'], 'password' => $this->account['key'], ...$body]);
        if ($answer instanceof Result) {
            return $answer;
        }
        [$status, $body] = $answer;
        $code = $body['meta']['status'] ?? null;
        if (! is_int($code)) {
            return self::fromStatus($status);
        }

        $id = self::scalar($body['data'][0] ?? null);
        $reason = self::answered($body['meta']['message'] ?? '', $code);

        return match ($code) {
            200 => $id === '' ? self::fromStatus($status) : Result::sent($id),
            1010 => Result::refused($reason),
            429, 1002, 1005, 1006, 1008, 1009, 1013, 1014, 1015 => Result::rejected($reason),
            default => Result::unknown($reason),
        };
    }
}
