<?php

namespace Negahi\Payamak\Providers;

use Negahi\Payamak\Balance;
use Negahi\Payamak\Delivery;
use Negahi\Payamak\DeliveryStatus;
use Negahi\Payamak\Failure;
use Negahi\Payamak\Result;

/**
 * @internal
 *
 * @see https://msgway.com/doc
 */
final class MsgWay extends HttpProvider
{
    public const NAME = 'msgway';

    public const URL = 'https://api.msgway.com';

    public const TEXTS = false;

    public const NUMERIC_TEMPLATES = true;

    public const POSITIONAL = true;

    public const CALLS = true;

    public const CALLS_WITH_TEMPLATES = true;

    protected const FAILURES = parent::FAILURES + [
        12 => Failure::TemplateMissing,
    ];

    protected function text(Delivery $delivery): Result
    {
        return Result::rejected('msgway sends only templates');
    }

    protected function voice(Delivery $delivery): Result
    {
        return $this->template($delivery);
    }

    protected function template(Delivery $delivery): Result
    {
        $body = [
            'mobile' => '+98'.substr($delivery->to, 1),
            'method' => $delivery->voice ? 'ivr' : 'sms',
            'templateID' => (int) $delivery->template,
        ];
        // A login code has its own field. The other values go by their order.
        foreach ($delivery->params as $param) {
            if ($param['name'] === 'code') {
                $body['code'] = $param['value'];
            } else {
                $body['params'][] = $param['value'];
            }
        }

        $answer = $this->post('/send', $body, ['apiKey' => $this->account['key']]);
        if ($answer instanceof Result) {
            return $answer;
        }
        [$status, $body] = $answer;
        $id = self::scalar($body['referenceid'] ?? null);
        $state = $body['status'] ?? null;
        if ($state === 'success' && $id !== '') {
            return Result::sent($id);
        }
        $error = $body['error'] ?? null;
        if ($state !== 'error' || ! is_array($error)) {
            return self::fromStatus($status);
        }
        $code = self::scalar($error['code'] ?? null);
        $reason = self::answered($error['message'] ?? '', is_numeric($code) ? (int) $code : $status);

        return $status < 500 ? self::reject($reason, $code, $status) : Result::unknown($reason);
    }

    public function status(string $id): DeliveryStatus|Result
    {
        $answer = $this->ask('/status', ['OTPReferenceID' => $id]);
        if ($answer instanceof Result) {
            return $answer;
        }

        return match ($answer['otpstatus'] ?? null) {
            'pending' => DeliveryStatus::Pending,
            'sent', 'operatorDelivered' => DeliveryStatus::Sent,
            'delivered', 'seen' => DeliveryStatus::Delivered,
            'notDelivered' => DeliveryStatus::Undelivered,
            'failed' => DeliveryStatus::Failed,
            default => DeliveryStatus::Unknown,
        };
    }

    public function credit(): Balance|Result
    {
        $answer = $this->ask('/balance/get');

        return $answer instanceof Result ? $answer : self::balance($answer['data']['balance'] ?? null, '');
    }

    /**
     * @param  array<string, string>  $body
     * @return array<mixed>|Result
     */
    private function ask(string $path, array $body = []): array|Result
    {
        $answer = $this->post($path, $body, ['apiKey' => $this->account['key']], form: $body === []);
        if ($answer instanceof Result) {
            return $answer;
        }
        [$status, $body] = $answer;
        if (($body['status'] ?? null) === 'success') {
            return $body;
        }
        $error = $body['error'] ?? null;
        if (! is_array($error)) {
            return self::fromStatus($status);
        }
        $code = self::scalar($error['code'] ?? null);

        return self::reject(self::answered($error['message'] ?? '', is_numeric($code) ? (int) $code : $status), $code, $status);
    }
}
