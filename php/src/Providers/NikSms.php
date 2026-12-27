<?php

namespace Negahi\Payamak\Providers;

use Illuminate\Http\Client\PendingRequest;
use Negahi\Payamak\Balance;
use Negahi\Payamak\Delivery;
use Negahi\Payamak\DeliveryStatus;
use Negahi\Payamak\Failure;
use Negahi\Payamak\Result;

/**
 * @internal
 *
 * @see https://niksms.com/fa/api-sms
 */
final class NikSms extends HttpProvider
{
    public const NAME = 'niksms';

    public const URL = 'https://niksms.com';

    public const KEY = 'PASSWORD';

    public const USERNAME = true;

    public const TEMPLATES = false;

    private const CODES = [
        2 => 'the provider had an unknown error',
        3 => "the account doesn't have enough credit",
        4 => "messages can't be sent at this hour",
        5 => 'the text has a filtered word',
        7 => "the sender line isn't active",
        8 => 'a value is missing or wrong',
        9 => 'the text is empty',
        10 => 'the sender line is wrong or belongs to someone else',
        11 => 'the number is wrong',
        12 => 'the kind of message is wrong',
        14 => 'the account is blocked',
        15 => 'the provider is updating its system',
        18 => "the account's time is over",
        19 => 'the username or the password is wrong',
    ];

    protected const FAILURES = [
        3 => Failure::NoCredit, 15 => Failure::Unreachable, 19 => Failure::InvalidKey,
    ];

    protected function text(Delivery $delivery): Result
    {
        $answer = $this->post('/api/v2/send/one', [
            'username' => $this->account['username'],
            'password' => $this->account['key'],
            'message' => $delivery->text,
            'senderNumber' => $this->account['sender'],
            'recipient' => $delivery->to,
            'localId' => (string) $delivery->id,
        ], form: true);
        if ($answer instanceof Result) {
            return $answer;
        }
        [$status, $body] = $answer;
        // The documentation doesn't say whether the answer is inside Data.
        $message = is_array($body['data'] ?? null) ? $body['data'] : $body;
        $code = $message['status'] ?? null;
        if (! is_int($code)) {
            return self::fromStatus($status);
        }

        $reason = self::answered(self::CODES[$code] ?? $message['warningmessage'] ?? '', $code);

        return match (true) {
            $code === 1, $code === 13 => Result::sent(self::scalar($message['nikid'] ?? $message['id'] ?? null)),
            $code === 11 => Result::refused($reason),
            $code === 2, ! isset(self::CODES[$code]) => Result::unknown($reason),
            default => self::reject($reason, $code),
        };
    }

    protected function template(Delivery $delivery): Result
    {
        return Result::rejected('NikSMS has no templates');
    }

    public function status(string $id): DeliveryStatus|Result
    {
        $answer = $this->post('/fa/publicapi/GetSmsDelivery', [
            'username' => $this->account['username'],
            'password' => $this->account['key'],
            'nikIds' => $id,
        ], form: true);
        if ($answer instanceof Result) {
            return $answer;
        }
        [$status, $codes] = $answer;
        if (! array_is_list($codes)) {
            return self::fromStatus($status);
        }

        // The documentation doesn't show this answer. Its codes are from https://github.com/sahand12/base-app.
        return match (self::scalar($codes[0] ?? null)) {
            '1', '2', '15', '16', '22' => DeliveryStatus::Pending,
            '3', '18' => DeliveryStatus::Sent,
            '21', '23', '24', '25' => DeliveryStatus::Undelivered,
            '9', '10' => DeliveryStatus::Blocked,
            '4', '6', '8', '11', '14', '17', '19', '20' => DeliveryStatus::Failed,
            default => DeliveryStatus::Unknown,
        };
    }

    public function credit(): Balance|Result
    {
        $response = $this->exchange(fn (PendingRequest $request) => $request->asForm()->post($this->url.'/fa/publicapi/GetCredit', [
            'username' => $this->account['username'],
            'password' => $this->account['key'],
        ]));
        if ($response instanceof Result) {
            return $response;
        }
        // The answer is only a number.
        $amount = self::scalar(json_decode($response->body(), true));

        return $amount === '' ? self::fromStatus($response->status()) : self::balance($amount, 'rial');
    }
}
