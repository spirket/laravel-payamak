<?php

namespace Negahi\Payamak\Providers;

use DateTimeZone;
use Negahi\Payamak\Balance;
use Negahi\Payamak\Delivery;
use Negahi\Payamak\DeliveryStatus;
use Negahi\Payamak\Failure;
use Negahi\Payamak\ReceivedMessage;
use Negahi\Payamak\Result;

/**
 * @internal
 *
 * @see https://payam-resan.com/web-service/
 */
final class PayamResan extends HttpProvider
{
    public const NAME = 'payamresan';

    public const URL = 'https://www.payam-resan.com/uapi/v4';

    public const NUMERIC_SENDER = true;

    public const POSITIONAL = true;

    public const SCHEDULES = true;

    /** The provider's examples give this limit for its version 3, and none for this one. */
    public const AT_ONCE = 99;

    public const CALLS = true;

    public const CALLS_READ_CODES = true;

    protected const FAILURES = [
        1 => Failure::InvalidKey, 11 => Failure::InvalidKey, 15 => Failure::RateLimited, 16 => Failure::RateLimited,
        17 => Failure::RateLimited, 18 => Failure::RateLimited, 19 => Failure::NoCredit, 20 => Failure::RateLimited,
        21 => Failure::RateLimited, 22 => Failure::RateLimited, 24 => Failure::RateLimited,
    ];

    protected function texts(array $deliveries): array
    {
        return $this->call($deliveries, '/Send', [
            'apiKey' => $this->account['key'],
            'sender' => (int) $this->account['sender'],
            'text' => $deliveries[0]->text,
            'recipients' => array_map(self::recipient(...), $deliveries),
            'sendTime' => $deliveries[0]->at?->setTimezone(new DateTimeZone(self::TEHRAN))->format('Y-m-d\TH:i:s'),
        ]);
    }

    protected function template(Delivery $delivery): Result
    {
        return $this->call([$delivery], '/SendTokenMulti', [
            'apiKey' => $this->account['key'],
            'templateKey' => $delivery->template,
            'recipients' => [self::recipient($delivery) + ['parameters' => $delivery->values()]],
        ])[0];
    }

    /** https://github.com/Mojeshahr/go-sms-webservice has this one, and the page above doesn't. */
    protected function voice(Delivery $delivery): Result
    {
        return $this->call([$delivery], '/SendVoiceOtp', self::recipient($delivery) + [
            'apiKey' => $this->account['key'],
            'code' => $delivery->text,
            'repeat' => false,
        ])[0];
    }

    protected function confirm(Delivery $delivery): Result
    {
        $answer = $this->post('/StatusByUserTraceId', [
            'apiKey' => $this->account['key'],
            'userTraceIds' => [(string) $delivery->id],
        ]);
        $message = is_array($answer) && ($answer[1]['success'] ?? null) === true ? $answer[1]['result'][0] ?? [] : [];
        $code = $message['statuscode'] ?? null;
        $id = self::scalar($message['id'] ?? null);

        return match (true) {
            $code === 8 => Result::rejected("the provider didn't get the message"),
            $code === 7, $code === 12 => Result::refused(self::answered($message['status'] ?? '', $code)),
            ! is_int($code), $code === 10, $id === '' => Result::unknown(''),
            default => Result::sent($id),
        };
    }

    /** @return array{destination: int, userTraceId: string} */
    private static function recipient(Delivery $delivery): array
    {
        return ['destination' => (int) ('98'.substr($delivery->to, 1)), 'userTraceId' => (string) $delivery->id];
    }

    /**
     * @param  non-empty-list<Delivery>  $deliveries
     * @param  array<string, mixed>  $body
     * @return non-empty-list<Result>
     */
    private function call(array $deliveries, string $path, array $body): array
    {
        $answer = $this->post($path, $body);
        if ($answer instanceof Result) {
            return self::forAll($deliveries, $answer);
        }
        [$status, $body] = $answer;
        if (($body['success'] ?? null) === true) {
            return array_map(static function (Delivery $delivery) use ($deliveries, $body, $status): Result {
                $id = self::scalar(self::entryOf($deliveries, $body['result'] ?? null, 'usertraceid', (string) $delivery->id)['id'] ?? null);

                return $id === '' ? self::fromStatus($status) : Result::sent($id);
            }, $deliveries);
        }
        $code = $body['errorcode'] ?? null;
        if (! is_int($code)) {
            return self::forAll($deliveries, self::fromStatus($status));
        }
        $reason = self::answered($body['error'] ?? '', $code);

        return self::forAll($deliveries, match ($code) {
            13 => Result::refused($reason),
            0, 100 => Result::unknown($reason),
            default => self::reject($reason, $code),
        });
    }

    public function status(string $id): DeliveryStatus|Result
    {
        $answer = $this->ask('/StatusById', ['ids' => [$id]]);
        if ($answer instanceof Result) {
            return $answer;
        }

        return match ($answer[0]['statuscode'] ?? null) {
            0, 2 => DeliveryStatus::Pending,
            1, 3 => DeliveryStatus::Sent,
            4 => DeliveryStatus::Delivered,
            5, 9, 11 => DeliveryStatus::Undelivered,
            7, 12, 15, 16 => DeliveryStatus::Blocked,
            6, 13, 14, 17 => DeliveryStatus::Failed,
            default => DeliveryStatus::Unknown,
        };
    }

    public function credit(): Balance|Result
    {
        $answer = $this->ask('/GetAccountInfo');

        return $answer instanceof Result ? $answer : self::balance($answer['credit'] ?? null, 'rial');
    }

    /** @return list<ReceivedMessage>|Result */
    public function received(): array|Result
    {
        $answer = $this->ask('/GetInbox');

        return $answer instanceof Result ? $answer : self::messages($answer, [
            'id' => 'id', 'from' => 'from', 'to' => 'to', 'text' => 'text', 'at' => 'time',
        ]);
    }

    /**
     * @param  array<string, mixed>  $body
     * @return array<mixed>|Result The answer's result.
     */
    private function ask(string $path, array $body = []): array|Result
    {
        $answer = $this->post($path, ['apiKey' => $this->account['key'], ...$body]);
        if ($answer instanceof Result) {
            return $answer;
        }
        [$status, $body] = $answer;
        $code = $body['errorcode'] ?? null;

        return match (true) {
            ($body['success'] ?? null) === true => is_array($body['result'] ?? null) ? $body['result'] : [],
            is_int($code) => self::reject(self::answered($body['error'] ?? '', $code), $code),
            default => self::fromStatus($status),
        };
    }
}
