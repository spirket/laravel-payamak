<?php

namespace Negahi\Payamak\Providers;

use DateTimeZone;
use Negahi\Payamak\Balance;
use Negahi\Payamak\Delivery;
use Negahi\Payamak\DeliveryStatus;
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

    public const CALLS = true;

    public const CALLS_READ_CODES = true;

    protected function text(Delivery $delivery): Result
    {
        return $this->call('/Send', [
            'apiKey' => $this->account['key'],
            'sender' => (int) $this->account['sender'],
            'text' => $delivery->text,
            'recipients' => [self::recipient($delivery)],
            'sendTime' => $delivery->at?->setTimezone(new DateTimeZone(self::TEHRAN))->format('Y-m-d\TH:i:s'),
        ]);
    }

    protected function template(Delivery $delivery): Result
    {
        return $this->call('/SendTokenMulti', [
            'apiKey' => $this->account['key'],
            'templateKey' => $delivery->template,
            'recipients' => [self::recipient($delivery) + ['parameters' => $delivery->values()]],
        ]);
    }

    /** https://github.com/Mojeshahr/go-sms-webservice has this one, and the page above doesn't. */
    protected function voice(Delivery $delivery): Result
    {
        return $this->call('/SendVoiceOtp', self::recipient($delivery) + [
            'apiKey' => $this->account['key'],
            'code' => $delivery->text,
            'repeat' => false,
        ]);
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

    /** @param array<string, mixed> $body */
    private function call(string $path, array $body): Result
    {
        $answer = $this->post($path, $body);
        if ($answer instanceof Result) {
            return $answer;
        }
        [$status, $body] = $answer;
        $success = ($body['success'] ?? null) === true;
        $id = self::scalar($body['result'][0]['id'] ?? null);
        if ($success && $id !== '') {
            return Result::sent($id);
        }
        $code = $body['errorcode'] ?? null;
        if ($success || ! is_int($code)) {
            return self::fromStatus($status);
        }
        $reason = self::answered($body['error'] ?? '', $code);

        return match ($code) {
            13 => Result::refused($reason),
            0, 100 => Result::unknown($reason),
            default => Result::rejected($reason),
        };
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
            is_int($code) => Result::rejected(self::answered($body['error'] ?? '', $code)),
            default => self::fromStatus($status),
        };
    }
}
