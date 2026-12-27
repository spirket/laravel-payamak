<?php

namespace Negahi\Payamak\Providers;

use Negahi\Payamak\Delivery;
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

    public const CALLS = true;

    public const CALLS_READ_CODES = true;

    protected function text(Delivery $delivery): Result
    {
        return $this->call('/Send', [
            'apiKey' => $this->account['key'],
            'sender' => (int) $this->account['sender'],
            'text' => $delivery->text,
            'recipients' => [self::recipient($delivery)],
            'sendTime' => null,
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
}
