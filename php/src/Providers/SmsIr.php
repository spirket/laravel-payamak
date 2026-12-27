<?php

namespace Negahi\Payamak\Providers;

use Negahi\Payamak\Balance;
use Negahi\Payamak\Delivery;
use Negahi\Payamak\DeliveryStatus;
use Negahi\Payamak\ReceivedMessage;
use Negahi\Payamak\Result;

/**
 * @internal
 *
 * @see https://sms.ir/rest-api/
 */
final class SmsIr extends HttpProvider
{
    public const NAME = 'smsir';

    public const URL = 'https://api.sms.ir/v1';

    public const NUMERIC_SENDER = true;

    public const NUMERIC_TEMPLATES = true;

    public const SCHEDULES = true;

    protected function text(Delivery $delivery): Result
    {
        $body = [
            'lineNumber' => (int) $this->account['sender'],
            'messageText' => $delivery->text,
            'mobiles' => [$delivery->to],
        ];
        if ($delivery->at !== null) {
            $body['sendDateTime'] = $delivery->at->getTimestamp();
        }

        return $this->call('/send/bulk', $body);
    }

    protected function template(Delivery $delivery): Result
    {
        return $this->call('/send/verify', [
            'mobile' => $delivery->to,
            'templateId' => (int) $delivery->template,
            'parameters' => $delivery->params,
        ]);
    }

    /** @param array<string, mixed> $body */
    private function call(string $path, array $body): Result
    {
        $answer = $this->post($path, $body, ['X-API-KEY' => $this->account['key']]);
        if ($answer instanceof Result) {
            return $answer;
        }
        [$status, $body] = $answer;
        $code = $body['status'] ?? null;
        if (! is_int($code)) {
            return self::fromStatus($status);
        }

        $reason = self::answered($body['message'] ?? '', $code);
        if ($code !== 1) {
            return match (true) {
                $code === 104, $code === 115 => Result::refused($reason),
                $code === 0, $code >= 500 => Result::unknown($reason),
                default => Result::rejected($reason),
            };
        }

        $data = is_array($body['data'] ?? null) ? $body['data'] : [];
        $ids = $data['messageids'] ?? null;
        if (is_array($ids) && $ids !== []) {
            // Each number has its own ID here, and these two say that it has none.
            $id = self::scalar($ids[0]);

            return match ($id) {
                '0' => Result::refused('the number is on the blacklist'),
                '' => Result::rejected('the number is wrong or the message is too long'),
                default => Result::sent($id),
            };
        }
        $id = self::scalar($data['messageid'] ?? null);

        return $id === '' || $id === '0' ? self::fromStatus($status) : Result::sent($id);
    }

    public function status(string $id): DeliveryStatus|Result
    {
        $answer = $this->ask('/send/'.rawurlencode($id));
        if ($answer instanceof Result) {
            return $answer;
        }

        return match ($answer['data']['deliverystate'] ?? null) {
            null => DeliveryStatus::Pending,
            1 => DeliveryStatus::Delivered,
            2 => DeliveryStatus::Undelivered,
            3, 5 => DeliveryStatus::Sent,
            4, 6 => DeliveryStatus::Failed,
            7 => DeliveryStatus::Blocked,
            default => DeliveryStatus::Unknown,
        };
    }

    public function credit(): Balance|Result
    {
        $answer = $this->ask('/credit');

        return $answer instanceof Result ? $answer : self::balance($answer['data'] ?? null, '');
    }

    /** @return list<ReceivedMessage>|Result */
    public function received(): array|Result
    {
        $answer = $this->ask('/receive/latest', ['count' => '100']);

        return $answer instanceof Result ? $answer : self::messages($answer['data'] ?? null, [
            'from' => 'mobile', 'to' => 'number', 'text' => 'messagetext', 'at' => 'receiveddatetime',
        ]);
    }

    /**
     * @param  array<string, string>  $query
     * @return array<mixed>|Result
     */
    private function ask(string $path, array $query = []): array|Result
    {
        $answer = $this->get($path, $query, ['X-API-KEY' => $this->account['key']]);
        if ($answer instanceof Result) {
            return $answer;
        }
        [$status, $body] = $answer;
        $code = $body['status'] ?? null;

        return match (true) {
            ! is_int($code) => self::fromStatus($status),
            $code !== 1 => Result::rejected(self::answered($body['message'] ?? '', $code)),
            default => $body,
        };
    }
}
