<?php

namespace Negahi\Payamak\Providers;

use DateTimeZone;
use Negahi\Payamak\Balance;
use Negahi\Payamak\Delivery;
use Negahi\Payamak\DeliveryStatus;
use Negahi\Payamak\Failure;
use Negahi\Payamak\ReceivedMessage;
use Negahi\Payamak\Result;

/**
 * @internal
 *
 * @see https://ghasedak.me/docs
 */
final class Ghasedak extends HttpProvider
{
    public const NAME = 'ghasedak';

    public const URL = 'https://gateway.ghasedak.me/rest/api/v1/WebService';

    public const NEEDS_SENDER = false;

    public const SCHEDULES = true;

    public const CALLS = true;

    public const CALLS_WITH_TEMPLATES = true;

    protected const FAILURES = parent::FAILURES + [
        418 => Failure::NoCredit,
    ];

    protected function text(Delivery $delivery): Result
    {
        $body = ['message' => $delivery->text, 'receptor' => $delivery->to, 'clientReferenceId' => (string) $delivery->id];
        if ($this->account['sender'] !== '') {
            $body['lineNumber'] = $this->account['sender'];
        }

        if ($delivery->at !== null) {
            $body['sendDate'] = $delivery->at->setTimezone(new DateTimeZone('UTC'))->format('Y-m-d\TH:i:s\Z');
        }

        return $this->call('/SendSingleSMS', $body);
    }

    protected function template(Delivery $delivery): Result
    {
        return $this->call('/SendOtpSMS', [
            'receptors' => [['mobile' => $delivery->to, 'clientReferenceId' => (string) $delivery->id]],
            'templateName' => $delivery->template,
            'inputs' => array_map(static fn (array $param): array => ['param' => $param['name'], 'value' => $param['value']], $delivery->params),
        ]);
    }

    protected function voice(Delivery $delivery): Result
    {
        if ($delivery->template === '') {
            $body = ['message' => $delivery->text, 'receptors' => [$delivery->to], 'clientReferenceId' => (string) $delivery->id, 'isVoice' => true];
            if ($this->account['sender'] !== '') {
                $body['lineNumber'] = $this->account['sender'];
            }

            return $this->call('/SendBulkSMS', $body);
        }

        $body = [
            'receptors' => [['mobile' => $delivery->to, 'clientReferenceId' => (string) $delivery->id]],
            'templateName' => $delivery->template,
            'isVoice' => true,
        ];
        foreach ($delivery->params as $param) {
            $name = $param['name'];
            if (! preg_match('/^param([1-9]|10)$/D', $name)) {
                if (count($delivery->params) > 1) {
                    return Result::rejected('the values of a template in a call need the names param1 to param10');
                }
                $name = 'param1';
            }
            $body[$name] = $param['value'];
        }

        return $this->call('/SendOtpWithParams', $body);
    }

    protected function confirm(Delivery $delivery): Result
    {
        $answer = $this->get('/CheckSmsStatus', ['Ids' => (string) $delivery->id, 'Type' => '2'], ['ApiKey' => $this->account['key']]);
        $message = $answer instanceof Result ? [] : $answer[1]['data'][0] ?? [];

        return match ($message['status'] ?? null) {
            1 => Result::rejected('the message was canceled'),
            2 => Result::refused('the number is on the blacklist'),
            3, 4, 5 => Result::sent(self::scalar($message['messageid'] ?? null)),
            default => Result::unknown(''),
        };
    }

    /** @param array<string, mixed> $body */
    private function call(string $path, array $body): Result
    {
        $answer = $this->post($path, $body, ['ApiKey' => $this->account['key']]);
        if ($answer instanceof Result) {
            return $answer;
        }
        [$status, $body] = $answer;
        $code = $body['statuscode'] ?? null;
        if (! is_int($code)) {
            return self::fromStatus($status);
        }

        $id = self::scalar($body['data']['items'][0]['messageid'] ?? $body['data']['receptors'][0]['messageid'] ?? $body['data']['messageid'] ?? null);
        $reason = self::answered($body['message'] ?? '', $code);

        return match (true) {
            $code === 200 && ($body['issuccess'] ?? false) === true && $id !== '' => Result::sent($id),
            $code >= 400 && $code <= 450 => self::reject($reason, $code),
            default => Result::unknown($reason),
        };
    }

    public function status(string $id): DeliveryStatus|Result
    {
        $answer = $this->ask('/CheckSmsStatus', ['Ids' => $id, 'Type' => '1']);
        if ($answer instanceof Result) {
            return $answer;
        }

        return match ($answer[0]['status'] ?? null) {
            1 => DeliveryStatus::Failed,
            2 => DeliveryStatus::Blocked,
            3 => DeliveryStatus::Sent,
            4 => DeliveryStatus::Undelivered,
            5 => DeliveryStatus::Delivered,
            default => DeliveryStatus::Unknown,
        };
    }

    public function credit(): Balance|Result
    {
        $answer = $this->ask('/GetAccountInformation');

        return $answer instanceof Result ? $answer : self::balance($answer['credit'] ?? null, 'rial');
    }

    /** @return list<ReceivedMessage>|Result */
    public function received(): array|Result
    {
        if ($this->account['sender'] === '') {
            return Result::rejected("GHASEDAK_SENDER isn't set");
        }
        $answer = $this->ask('/GetReceivedSmses', ['LineNumber' => $this->account['sender'], 'IsRead' => 'false']);

        return $answer instanceof Result ? $answer : self::messages($answer['items'] ?? null, [
            'id' => 'id', 'from' => 'sender', 'to' => 'linenumber', 'text' => 'message', 'at' => 'receivedate',
        ]);
    }

    /**
     * @param  array<string, string>  $query
     * @return array<mixed>|Result The answer's data.
     */
    private function ask(string $path, array $query = []): array|Result
    {
        $answer = $this->get($path, $query, ['ApiKey' => $this->account['key']]);
        if ($answer instanceof Result) {
            return $answer;
        }
        [$status, $body] = $answer;
        $code = (int) ($body['statuscode'] ?? $status);

        return match ($body['issuccess'] ?? null) {
            true => is_array($body['data'] ?? null) ? $body['data'] : [],
            false => self::reject(self::answered($body['message'] ?? '', $code), $code),
            default => self::fromStatus($status),
        };
    }
}
