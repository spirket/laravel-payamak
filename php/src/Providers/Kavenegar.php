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
 * @see https://kavenegar.com/rest.html
 */
class Kavenegar extends HttpProvider
{
    public const NAME = 'kavenegar';

    public const URL = 'https://api.kavenegar.com/v1';

    public const NEEDS_SENDER = false;

    public const POSITIONAL = true;

    public const SCHEDULES = true;

    public const AT_ONCE = 200;

    public const CALLS = true;

    public const CALLS_WITH_TEMPLATES = true;

    /**
     * A template's values, and how many spaces the provider takes in each.
     *
     * @var array<string, int>
     */
    protected const SPACES = ['token' => 0, 'token2' => 0, 'token3' => 0, 'token10' => 5, 'token20' => 8];

    protected const FAILURES = [
        403 => Failure::InvalidKey, 409 => Failure::Unreachable, 418 => Failure::NoCredit, 424 => Failure::TemplateMissing,
        429 => Failure::RateLimited, 451 => Failure::RateLimited,
    ];

    protected function texts(array $deliveries): array
    {
        $form = [
            'receptor' => implode(',', self::numbers($deliveries)),
            'message' => $deliveries[0]->text,
            'localid' => implode(',', array_map(static fn (Delivery $delivery): string => (string) $delivery->id, $deliveries)),
        ];
        if ($this->account['sender'] !== '') {
            $form['sender'] = $this->account['sender'];
        }
        if ($deliveries[0]->at !== null) {
            $form['date'] = (string) $deliveries[0]->at->getTimestamp();
        }

        return $this->call($deliveries, '/sms/send.json', $form);
    }

    protected function voice(Delivery $delivery): Result
    {
        if ($delivery->template !== '') {
            return $this->template($delivery);
        }

        return $this->call([$delivery], '/call/maketts.json', [
            'receptor' => $delivery->to, 'message' => $delivery->text, 'localid' => (string) $delivery->id,
        ])[0];
    }

    protected function template(Delivery $delivery): Result
    {
        $form = ['receptor' => $delivery->to, 'template' => $delivery->template];
        foreach ($delivery->params as $i => $param) {
            $name = $param['name'];
            if (! isset(static::SPACES[$name])) {
                if ($i > 2) {
                    return Result::rejected("the template's values after the third need the names token10 and token20");
                }
                $name = array_keys(static::SPACES)[$i];
            }
            $form[$name] = self::value($param['value'], static::SPACES[$name]);
        }

        if ($delivery->voice) {
            $form['type'] = 'call';
        }

        return $this->call([$delivery], '/verify/lookup.json', $form)[0];
    }

    /**
     * Puts no-break spaces in a value with more spaces than the provider takes. They look the same on a phone, and with
     * normal ones the message is sure to be refused.
     */
    private static function value(string $value, int $spaces): string
    {
        $words = preg_split('/\s+/u', $value, -1, PREG_SPLIT_NO_EMPTY) ?: [];

        return implode(count($words) - 1 > $spaces ? "\u{a0}" : ' ', $words);
    }

    /** Kavenegar doesn't send a localid twice. It returns the first message. */
    protected function confirm(Delivery $delivery): Result
    {
        if ($delivery->template !== '') {
            return Result::unknown('');
        }

        return self::repeated($delivery->voice ? $this->voice($delivery) : $this->text($delivery));
    }

    /**
     * @param  non-empty-list<Delivery>  $deliveries
     * @param  array<string, string>  $form
     * @return non-empty-list<Result>
     */
    protected function call(array $deliveries, string $path, array $form): array
    {
        return $this->read($deliveries, $this->post('/'.rawurlencode($this->account['key']).$path, $form, form: true));
    }

    /**
     * @param  non-empty-list<Delivery>  $deliveries
     * @param  array{int, array<mixed>}|Result  $answer
     * @return non-empty-list<Result>
     */
    final protected function read(array $deliveries, array|Result $answer): array
    {
        if ($answer instanceof Result) {
            return self::forAll($deliveries, $answer);
        }
        [$status, $body] = $answer;
        $code = $body['return']['status'] ?? null;
        if (! is_int($code)) {
            return self::forAll($deliveries, self::fromStatus($status));
        }

        $reason = self::answered($body['return']['message'] ?? '', $code);
        if ($code !== 200) {
            return self::forAll($deliveries, match (true) {
                $code === 411 => Result::refused($reason),
                $code === 431 => Result::rejected(self::answered('a value of the template has a space, a line break, or an underscore. A value with spaces needs %token10 or %token20 in the template', 431)),
                $code >= 500 => Result::unknown($reason),
                default => self::reject($reason, $code),
            });
        }

        // A call's answer has one message without a list.
        $entries = isset($body['entries']['messageid']) ? [$body['entries']] : $body['entries'] ?? [];

        return array_map(static fn (Delivery $delivery): Result => self::result(
            self::entryOf($deliveries, $entries, 'receptor', substr($delivery->to, 1)), $status,
        ), $deliveries);
    }

    /** @param array<mixed> $entry */
    private static function result(array $entry, int $status): Result
    {
        $id = self::scalar($entry['messageid'] ?? null);
        if ($id === '') {
            return self::fromStatus($status);
        }
        $code = (int) ($entry['status'] ?? 0);
        $reason = self::answered($entry['statustext'] ?? '', $code);

        return match (true) {
            $id === '0', $code === 14 => Result::refused($reason),
            in_array($code, [6, 11, 13, 100], true) => Result::rejected($reason),
            default => Result::sent($id),
        };
    }

    public function status(string $id): DeliveryStatus|Result
    {
        $answer = $this->ask('/sms/status.json', ['messageid' => $id]);
        if ($answer instanceof Result) {
            return $answer;
        }

        return match ($answer[0]['status'] ?? null) {
            1, 2 => DeliveryStatus::Pending,
            4, 5 => DeliveryStatus::Sent,
            10 => DeliveryStatus::Delivered,
            11 => DeliveryStatus::Undelivered,
            14 => DeliveryStatus::Blocked,
            6, 13 => DeliveryStatus::Failed,
            default => DeliveryStatus::Unknown,
        };
    }

    public function credit(): Balance|Result
    {
        $answer = $this->ask('/account/info.json');

        return $answer instanceof Result ? $answer : self::balance($answer['remaincredit'] ?? null, 'rial');
    }

    /** @return list<ReceivedMessage>|Result */
    public function received(): array|Result
    {
        if ($this->account['sender'] === '') {
            return Result::rejected(strtoupper(static::NAME)."_SENDER isn't set");
        }
        $answer = $this->ask('/sms/receive.json', ['linenumber' => $this->account['sender'], 'isread' => '0']);

        return $answer instanceof Result ? $answer : self::messages($answer, [
            'id' => 'messageid', 'from' => 'sender', 'to' => 'receptor', 'text' => 'message', 'at' => 'date',
        ]);
    }

    /**
     * @param  array<string, string>  $form
     * @return array<mixed>|Result The answer's entries.
     */
    protected function ask(string $path, array $form = []): array|Result
    {
        return self::entries($this->post('/'.rawurlencode($this->account['key']).$path, $form, form: true));
    }

    /**
     * @param  array{int, array<mixed>}|Result  $answer
     * @return array<mixed>|Result
     */
    final protected static function entries(array|Result $answer): array|Result
    {
        if ($answer instanceof Result) {
            return $answer;
        }
        [$status, $body] = $answer;
        $code = $body['return']['status'] ?? null;

        return match (true) {
            ! is_int($code) => self::fromStatus($status),
            $code !== 200 => self::reject(self::answered($body['return']['message'] ?? '', $code), $code),
            default => is_array($body['entries'] ?? null) ? $body['entries'] : [],
        };
    }
}
