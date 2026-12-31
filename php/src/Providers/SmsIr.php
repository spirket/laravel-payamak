<?php

namespace Negahi\Payamak\Providers;

use Negahi\Payamak\Balance;
use Negahi\Payamak\Delivery;
use Negahi\Payamak\DeliveryStatus;
use Negahi\Payamak\Failure;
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

    public const AT_ONCE = 100;

    protected const FAILURES = [
        10 => Failure::InvalidKey, 11 => Failure::InvalidKey, 20 => Failure::RateLimited, 102 => Failure::NoCredit,
        113 => Failure::TemplateMissing,
    ];

    protected function texts(array $deliveries): array
    {
        $body = [
            'lineNumber' => (int) $this->account['sender'],
            'messageText' => $deliveries[0]->text,
            'mobiles' => self::numbers($deliveries),
        ];
        if ($deliveries[0]->at !== null) {
            $body['sendDateTime'] = $deliveries[0]->at->getTimestamp();
        }

        return $this->call($deliveries, '/send/bulk', $body);
    }

    protected function template(Delivery $delivery): Result
    {
        return $this->call([$delivery], '/send/verify', [
            'mobile' => $delivery->to,
            'templateId' => (int) $delivery->template,
            'parameters' => $delivery->params,
        ])[0];
    }

    /**
     * @param  non-empty-list<Delivery>  $deliveries
     * @param  array<string, mixed>  $body
     * @return non-empty-list<Result>
     */
    private function call(array $deliveries, string $path, array $body): array
    {
        $answer = $this->post($path, $body, ['X-API-KEY' => $this->account['key']]);
        if ($answer instanceof Result) {
            return self::forAll($deliveries, $answer);
        }
        [$status, $body] = $answer;
        $code = $body['status'] ?? null;
        if (! is_int($code)) {
            return self::forAll($deliveries, self::fromStatus($status));
        }

        $reason = self::answered($body['message'] ?? '', $code);
        if ($code !== 1) {
            return self::forAll($deliveries, match (true) {
                $code === 104, $code === 115 => Result::refused($reason),
                $code === 0, $code >= 500 => Result::unknown($reason),
                default => self::reject($reason, $code),
            });
        }

        $data = is_array($body['data'] ?? null) ? $body['data'] : [];
        $ids = is_array($data['messageids'] ?? null) ? array_values($data['messageids']) : [];
        $id = self::scalar($data['messageid'] ?? null);
        if ($ids === [] && $id !== '' && $id !== '0') {
            return self::forAll($deliveries, Result::sent($id));
        }
        // The IDs are in the order of the numbers, so a list of another length can't be read.
        if ($ids === [] || (count($ids) !== count($deliveries) && count($deliveries) > 1)) {
            return self::forAll($deliveries, self::fromStatus($status));
        }

        return array_map(static function (int $i) use ($ids): Result {
            $id = self::scalar($ids[$i]);

            return match ($id) {
                '0' => Result::refused('the number is on the blacklist'),
                '' => Result::rejected('the number is wrong or the message is too long'),
                default => Result::sent($id),
            };
        }, array_keys($deliveries));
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
            $code !== 1 => self::reject(self::answered($body['message'] ?? '', $code), $code),
            default => $body,
        };
    }
}
