<?php

namespace Negahi\Payamak\Providers;

use Negahi\Payamak\Delivery;
use Negahi\Payamak\Result;

/**
 * @internal
 *
 * @see https://niksms.com/fa/api-sms
 */
final class NikSms extends HttpProvider
{
    public const NAME = 'niksms';

    public const URL = 'https://niksms.com/api/v2';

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

    protected function text(Delivery $delivery): Result
    {
        $answer = $this->post('/send/one', [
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
            default => Result::rejected($reason),
        };
    }

    protected function template(Delivery $delivery): Result
    {
        return Result::rejected('NikSMS has no templates');
    }
}
