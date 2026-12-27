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
 * @see https://raygansms.com/Upload/RestFulSmsWebservice.pdf
 */
final class RayganSms extends HttpProvider
{
    public const NAME = 'raygansms';

    public const URL = 'https://www.raygansms.com/api/smsAPI';

    public const KEY = 'PASSWORD';

    public const USERNAME = true;

    public const TEMPLATES = false;

    public const SCHEDULES = true;

    protected const FAILURES = [
        3003 => Failure::NoCredit,
    ];

    protected function text(Delivery $delivery): Result
    {
        $answer = $this->post('/SendMessage', [
            'PhoneNumber' => $this->account['sender'],
            'Message' => $delivery->text,
            'Mobiles' => [$delivery->to],
            'UserGroupID' => (string) $delivery->id,
            // A time in the past sends the message now.
            'SendDateInTimeStamp' => $delivery->at?->getTimestamp() ?? 0,
        ], $this->basicAuth());
        if ($answer instanceof Result) {
            return $answer;
        }
        [$status, $body] = $answer;
        $code = $body['code'] ?? null;
        if (! is_int($code)) {
            return self::fromStatus($status);
        }

        $id = self::scalar($body['result'] ?? null);
        $reason = self::answered($body['message'] ?? '', $code);

        return match (true) {
            $code === 0 && $id !== '' => Result::sent($id),
            $code >= 1001 && $code <= 2009, $code === 3003, $code === 3004 => self::reject($reason, $code),
            default => Result::unknown($reason),
        };
    }

    protected function template(Delivery $delivery): Result
    {
        return Result::rejected('Raygan SMS has no templates');
    }

    public function status(string $id): DeliveryStatus|Result
    {
        $answer = $this->ask('/GroupMessageStatus', ['GroupMessageId' => $id]);
        if ($answer instanceof Result) {
            return $answer;
        }
        $group = $answer['result'][0] ?? [];

        return match ($group['statuscode'] ?? null) {
            2 => DeliveryStatus::Pending,
            3 => DeliveryStatus::Failed,
            default => match (self::scalar($group['receivedmsgs'][0]['status'] ?? null)) {
                'x' => DeliveryStatus::Pending,
                '1' => DeliveryStatus::Delivered,
                '2' => DeliveryStatus::Undelivered,
                '8' => DeliveryStatus::Sent,
                '16', '23', '27' => DeliveryStatus::Failed,
                default => DeliveryStatus::Unknown,
            },
        };
    }

    public function credit(): Balance|Result
    {
        $answer = $this->ask('/GetCredit');

        return $answer instanceof Result ? $answer : self::balance($answer['result'] ?? null, '');
    }

    /**
     * @param  array<string, string>  $body
     * @return array<mixed>|Result
     */
    private function ask(string $path, array $body = []): array|Result
    {
        $answer = $this->post($path, $body, $this->basicAuth());
        if ($answer instanceof Result) {
            return $answer;
        }
        [$status, $body] = $answer;
        $code = $body['code'] ?? null;

        return match (true) {
            ! is_int($code) => self::fromStatus($status),
            $code !== 0 => self::reject(self::answered($body['message'] ?? '', $code), $code),
            default => $body,
        };
    }
}
