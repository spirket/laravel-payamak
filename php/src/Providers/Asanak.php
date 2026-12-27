<?php

namespace Negahi\Payamak\Providers;

use Negahi\Payamak\Balance;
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

    public const CALL_URL = 'https://callapi.asanak.com/v1';

    public const CALLS = true;

    public const CALLS_READ_CODES = true;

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

    protected function voice(Delivery $delivery): Result
    {
        $answer = $this->post('/call/otp', [
            'username' => $this->account['username'],
            'password' => $this->account['key'],
            'code' => $delivery->text,
            'destination' => $delivery->to,
        ]);
        if ($answer instanceof Result) {
            return $answer;
        }
        [$status, $body] = $answer;
        $id = self::scalar($body['call_id'] ?? null);

        return ($body['success'] ?? null) === true && $id !== '' ? Result::sent($id) : self::fromStatus($status);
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

    public function credit(): Balance|Result
    {
        $answer = $this->post('/getrialcredit', ['username' => $this->account['username'], 'password' => $this->account['key']]);
        if ($answer instanceof Result) {
            return $answer;
        }
        [$status, $body] = $answer;
        $code = $body['meta']['status'] ?? null;

        return match (true) {
            ! is_int($code) => self::fromStatus($status),
            $code !== 200 => Result::rejected(self::answered($body['meta']['message'] ?? '', $code)),
            default => self::balance($body['data']['credit'] ?? null, 'rial'),
        };
    }
}
