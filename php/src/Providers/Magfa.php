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
 * @see https://messaging.magfa.com/ui/?public/wiki/api/http_v2
 */
final class Magfa extends HttpProvider
{
    public const NAME = 'magfa';

    public const URL = 'https://sms.magfa.com/api/http/sms/v2';

    public const KEY = 'PASSWORD';

    public const USERNAME = true;

    public const TEMPLATES = false;

    public const AT_ONCE = 100;

    private const CODES = [
        1 => 'the number is wrong',
        2 => 'the sender line is wrong',
        8 => "messages can't be sent at this hour",
        13 => 'the text is empty',
        14 => "the account doesn't have enough credit",
        15 => 'the provider had an internal error',
        16 => "the account isn't active",
        17 => "the account's time is over",
        18 => 'the username, the domain, or the password is wrong',
        20 => 'the sender line belongs to someone else',
        23 => 'the provider is busy',
        27 => "the number is on the operator's blacklist",
        28 => "the number's prefix is blocked",
        29 => "the server's IP address isn't allowed",
        30 => 'the text is too long',
        31 => "the request can't be read",
        33 => 'the receiver blocked the sender line',
        35 => "the text has a character that isn't allowed",
    ];

    protected const FAILURES = [
        14 => Failure::NoCredit, 18 => Failure::InvalidKey, 23 => Failure::Unreachable,
    ];

    protected function texts(array $deliveries): array
    {
        $answer = $this->post('/send', [
            'senders' => [$this->account['sender']],
            'recipients' => self::numbers($deliveries),
            'messages' => [$deliveries[0]->text],
            'uids' => array_map(static fn (Delivery $delivery): int => $delivery->id, $deliveries),
        ], $this->basicAuth());
        if ($answer instanceof Result) {
            return self::forAll($deliveries, $answer);
        }
        [$status, $body] = $answer;
        $whole = $body['status'] ?? null;

        return array_map(static function (Delivery $delivery) use ($deliveries, $body, $status, $whole): Result {
            $message = self::entryOf($deliveries, $body['messages'] ?? null, 'recipient', substr($delivery->to, 1));
            $code = $whole === 0 ? $message['status'] ?? null : $whole;
            if (! is_int($code)) {
                return self::fromStatus($status);
            }
            $id = self::scalar($message['id'] ?? null);
            $reason = self::answered(self::CODES[$code] ?? '', $code);

            return match (true) {
                $code === 0 && $id !== '' => Result::sent($id),
                $code === 1, $code === 27 => Result::refused($reason),
                $code === 15, ! isset(self::CODES[$code]) => Result::unknown($reason),
                default => self::reject($reason, $code),
            };
        }, $deliveries);
    }

    protected function template(Delivery $delivery): Result
    {
        return Result::rejected('Magfa has no templates');
    }

    protected function confirm(Delivery $delivery): Result
    {
        $answer = $this->get("/mid/$delivery->id", headers: $this->basicAuth());
        $body = $answer instanceof Result ? [] : $answer[1];
        $id = self::scalar($body['mid'] ?? null);

        return ($body['status'] ?? null) !== 0 || $id === '' || $id === '-1' ? Result::unknown('') : Result::sent($id);
    }

    public function status(string $id): DeliveryStatus|Result
    {
        $answer = $this->ask('/statuses/'.rawurlencode($id));
        if ($answer instanceof Result) {
            return $answer;
        }

        return match ($answer['dlrs'][0]['status'] ?? null) {
            0 => DeliveryStatus::Pending,
            1 => DeliveryStatus::Delivered,
            2 => DeliveryStatus::Undelivered,
            8 => DeliveryStatus::Sent,
            16 => DeliveryStatus::Failed,
            default => DeliveryStatus::Unknown,
        };
    }

    public function credit(): Balance|Result
    {
        $answer = $this->ask('/balance');

        return $answer instanceof Result ? $answer : self::balance($answer['balance'] ?? null, '');
    }

    /** @return list<ReceivedMessage>|Result */
    public function received(): array|Result
    {
        $answer = $this->ask('/messages/100');

        return $answer instanceof Result ? $answer : self::messages($answer['messages'] ?? null, [
            'from' => 'sendernumber', 'to' => 'recipientnumber', 'text' => 'body', 'at' => 'date',
        ]);
    }

    /** @return array<mixed>|Result */
    private function ask(string $path): array|Result
    {
        $answer = $this->get($path, headers: $this->basicAuth());
        if ($answer instanceof Result) {
            return $answer;
        }
        [$status, $body] = $answer;
        $code = $body['status'] ?? null;

        return match (true) {
            ! is_int($code) => self::fromStatus($status),
            $code !== 0 => self::reject(self::answered(self::CODES[$code] ?? '', $code), $code),
            default => $body,
        };
    }
}
