<?php

namespace Negahi\Payamak\Providers;

use Negahi\Payamak\Balance;
use Negahi\Payamak\Delivery;
use Negahi\Payamak\DeliveryStatus;
use Negahi\Payamak\Failure;
use Negahi\Payamak\Result;

/**
 * Melipayamak and Farapayamak are two accounts of one API.
 *
 * @internal
 */
abstract class PayamakPanel extends HttpProvider
{
    public const URL = 'https://rest.payamak-panel.com/api/SendSMS';

    public const USERNAME = true;

    public const NUMERIC_TEMPLATES = true;

    public const POSITIONAL = true;

    /** What the codes mean, which come without a text. */
    protected const CODES = [
        -112 => "the account's access is off",
        -111 => "the server's IP address isn't allowed",
        -110 => 'an API key is needed in place of the password',
        -109 => 'the allowed IP addresses must be set in the panel',
        -108 => "the server's IP address is blocked",
        -100 => 'the provider had an internal error',
        -10 => 'a value of the template has a link, an IP address, or an email address',
        -7 => 'the sender line has a problem',
        -6 => 'the provider had an internal error',
        -5 => "the values don't match the template",
        -4 => "the template doesn't exist or isn't approved",
        -3 => "the sender line isn't defined",
        -2 => 'only one number is allowed',
        -1 => "the account can't use this web service",
        0 => 'the username or the API key is wrong',
        2 => "the account doesn't have enough credit",
        3 => 'the daily limit is reached',
        4 => 'the volume limit is reached',
        5 => 'the sender line is wrong',
        6 => 'the provider is updating its system',
        7 => 'the text has a filtered word',
        9 => "public lines can't send through the web service",
        10 => "the account isn't active",
        11 => "the message wasn't sent",
        12 => "the account's documents aren't complete",
        14 => 'the text has a link',
        15 => 'a message to more than one number needs «لغو11» at its end',
        16 => 'the message has no recipient',
        17 => 'the text is empty',
        18 => 'the number is wrong',
        19 => 'the limit of the web service is reached',
    ];

    /** Whether the code 35 is the blacklist. Otherwise it is any wrong input. */
    protected const BLACKLIST_CODE = false;

    protected const FAILURES = [
        -110 => Failure::InvalidKey, -4 => Failure::TemplateMissing, 0 => Failure::InvalidKey, 2 => Failure::NoCredit,
        3 => Failure::RateLimited, 4 => Failure::RateLimited, 6 => Failure::Unreachable, 19 => Failure::RateLimited,
    ];

    protected function text(Delivery $delivery): Result
    {
        return $this->call('/SendSMS', [
            'username' => $this->account['username'],
            'password' => $this->account['key'],
            'to' => $delivery->to,
            'from' => $this->account['sender'],
            'text' => $delivery->text,
            'isflash' => false,
        ]);
    }

    protected function template(Delivery $delivery): Result
    {
        $text = implode(';', $delivery->values());
        if (substr_count($text, ';') >= max(count($delivery->params), 1)) {
            return Result::rejected('a value of the template has a semicolon, which separates the values here');
        }

        return $this->call('/BaseServiceNumber', [
            'username' => $this->account['username'],
            'password' => $this->account['key'],
            'text' => $text,
            'to' => $delivery->to,
            'bodyId' => (int) $delivery->template,
        ]);
    }

    /** @param array<string, mixed> $body */
    private function call(string $path, array $body): Result
    {
        $answer = $this->post($path, $body);
        if ($answer instanceof Result) {
            return $answer;
        }
        [$status, $body] = $answer;
        $value = self::scalar($body['value'] ?? null);
        $returned = $body['retstatus'] ?? null;
        if (! isset($body['value']) || ! is_int($returned)) {
            return self::fromStatus($status);
        }

        $isId = strlen($value) > 3 && ctype_digit($value);
        if ($isId && $returned === 1) {
            return Result::sent($value);
        }
        $code = ! $isId && preg_match('/^-?\d+$/D', $value) ? (int) $value : $returned;
        if (static::BLACKLIST_CODE && ($code === 35 || $returned === 35)) {
            return Result::refused(self::answered('the number is on the blacklist', 35));
        }

        $known = isset(self::CODES[$code]);
        $reason = self::answered(self::CODES[$code] ?? $body['strretstatus'] ?? '', $code);

        return match (true) {
            $code === 18 => Result::refused($reason),
            $code === -6, $code === -100, ! $known && $returned === 1 => Result::unknown($reason),
            default => self::reject($reason, $code),
        };
    }

    public function status(string $id): DeliveryStatus|Result
    {
        $answer = $this->ask('/GetDeliveries2', ['recID' => $id]);
        if ($answer instanceof Result) {
            return $answer;
        }

        return match ($answer) {
            '400' => DeliveryStatus::Pending,
            '0', '8', '200' => DeliveryStatus::Sent,
            '1' => DeliveryStatus::Delivered,
            '2' => DeliveryStatus::Undelivered,
            '35' => DeliveryStatus::Blocked,
            '3', '16', '300', '500' => DeliveryStatus::Failed,
            default => DeliveryStatus::Unknown,
        };
    }

    public function credit(): Balance|Result
    {
        $answer = $this->ask('/GetCredit');

        return $answer instanceof Result ? $answer : self::balance($answer, 'messages');
    }

    /** @param array<string, string> $body */
    private function ask(string $path, array $body = []): string|Result
    {
        $answer = $this->post($path, ['username' => $this->account['username'], 'password' => $this->account['key'], ...$body]);
        if ($answer instanceof Result) {
            return $answer;
        }
        [$status, $body] = $answer;
        $returned = $body['retstatus'] ?? null;

        return match (true) {
            ! isset($body['value']) || ! is_int($returned) => self::fromStatus($status),
            $returned !== 1 => self::reject(self::answered(self::CODES[$returned] ?? $body['strretstatus'] ?? '', $returned), $returned),
            default => self::scalar($body['value']),
        };
    }
}
