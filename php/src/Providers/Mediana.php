<?php

namespace Negahi\Payamak\Providers;

use Negahi\Payamak\Delivery;
use Negahi\Payamak\Result;

/**
 * @internal
 *
 * @see https://apidoc.mediana.ir/
 */
final class Mediana extends HttpProvider
{
    public const NAME = 'mediana';

    public const URL = 'https://api.mediana.ir';

    public const NEEDS_SENDER = false;

    public const CALLS = true;

    public const CALLS_READ_CODES = true;

    protected function text(Delivery $delivery): Result
    {
        return $this->call('/sms/v1/send/sms', ['recipients' => [$delivery->to], 'messageText' => $delivery->text, ...$this->line()]);
    }

    protected function template(Delivery $delivery): Result
    {
        return $this->call('/sms/v1/send/pattern', [
            'recipients' => [$delivery->to],
            'patternCode' => $delivery->template,
            'parameters' => self::named($delivery),
            ...$this->line(),
        ]);
    }

    protected function voice(Delivery $delivery): Result
    {
        return $this->call('/Voip/v1/send/otp', ['recipient' => $delivery->to, 'otp' => $delivery->text]);
    }

    /**
     * Without a line, Mediana chooses one for this type of message.
     *
     * @return array<string, string>
     */
    private function line(): array
    {
        return $this->account['sender'] === '' ? ['type' => 'Informational'] : ['sendingNumber' => $this->account['sender']];
    }

    /** @param array<string, mixed> $body */
    private function call(string $path, array $body): Result
    {
        $answer = $this->post($path, $body, ['X-API-KEY' => $this->account['key']]);
        if ($answer instanceof Result) {
            return $answer;
        }
        [$status, $body] = $answer;
        if (! is_array($body['meta'] ?? null)) {
            return self::fromStatus($status);
        }
        if ($status >= 300) {
            $code = (int) ($body['meta']['errors'][0]['errorcode'] ?? 0) ?: $status;
            $reason = self::answered($body['meta']['errormessage'] ?? '', $code);

            return match (true) {
                $code === 1041, $code === 1047 => Result::refused($reason),
                $code === 1021, $status >= 500 => Result::unknown($reason),
                default => Result::rejected($reason),
            };
        }

        $data = is_array($body['data'] ?? null) ? $body['data'] : [];
        $id = self::scalar($data['requestid'] ?? null);

        return match (true) {
            ($data['succeed'] ?? null) === false => Result::rejected(self::answered($data['message'] ?? '', $status)),
            $id === '' => self::fromStatus($status),
            ($data['smsitems'][0]['isinblacklist'] ?? false) === true => Result::refused('the number is on the blacklist'),
            default => Result::sent($id),
        };
    }
}
