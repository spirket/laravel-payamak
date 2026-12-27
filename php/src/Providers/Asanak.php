<?php

namespace Negahi\Payamak\Providers;

use Negahi\Payamak\Balance;
use Negahi\Payamak\Delivery;
use Negahi\Payamak\Failure;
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

    /** The documentation has no limit. */
    public const AT_ONCE = 100;

    public const CALL_URL = 'https://callapi.asanak.com/v1';

    public const CALLS = true;

    public const CALLS_READ_CODES = true;

    protected const FAILURES = [
        429 => Failure::RateLimited, 1002 => Failure::InvalidKey, 1006 => Failure::NoCredit,
    ];

    protected function texts(array $deliveries): array
    {
        return $this->call($deliveries, '/sendsms', [
            'source' => $this->account['sender'],
            'destination' => implode(',', self::numbers($deliveries)),
            'message' => $deliveries[0]->text,
        ]);
    }

    protected function template(Delivery $delivery): Result
    {
        return $this->call([$delivery], '/template', [
            'template_id' => (int) $delivery->template,
            'destination' => $delivery->to,
            'parameters' => self::named($delivery),
        ])[0];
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

    /**
     * @param  non-empty-list<Delivery>  $deliveries
     * @param  array<string, mixed>  $body
     * @return non-empty-list<Result>
     */
    private function call(array $deliveries, string $path, array $body): array
    {
        $answer = $this->post($path, ['username' => $this->account['username'], 'password' => $this->account['key'], ...$body]);
        if ($answer instanceof Result) {
            return self::forAll($deliveries, $answer);
        }
        [$status, $body] = $answer;
        $code = $body['meta']['status'] ?? null;
        if (! is_int($code)) {
            return self::forAll($deliveries, self::fromStatus($status));
        }
        if ($code === 200) {
            // The IDs are in the order of the numbers, so a list of another length can't be read.
            $ids = is_array($body['data'] ?? null) ? $body['data'] : [];
            $readable = count($deliveries) === 1 || count($ids) === count($deliveries);

            return array_map(static function (int $i) use ($ids, $readable, $status): Result {
                $id = $readable ? self::scalar($ids[$i] ?? null) : '';

                return $id === '' ? self::fromStatus($status) : Result::sent($id);
            }, array_keys($deliveries));
        }

        $reason = self::answered($body['meta']['message'] ?? '', $code);

        return self::forAll($deliveries, match ($code) {
            1010 => Result::refused($reason),
            429, 1002, 1005, 1006, 1008, 1009, 1013, 1014, 1015 => self::reject($reason, $code),
            default => Result::unknown($reason),
        });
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
            $code !== 200 => self::reject(self::answered($body['meta']['message'] ?? '', $code), $code),
            default => self::balance($body['data']['credit'] ?? null, 'rial'),
        };
    }
}
