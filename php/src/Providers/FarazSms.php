<?php

namespace Negahi\Payamak\Providers;

use Negahi\Payamak\Balance;
use Negahi\Payamak\Delivery;
use Negahi\Payamak\DeliveryStatus;
use Negahi\Payamak\Failure;
use Negahi\Payamak\Outcome;
use Negahi\Payamak\ReceivedMessage;
use Negahi\Payamak\Result;

/**
 * @internal
 *
 * @see https://docs.farazsms.com/
 */
final class FarazSms extends HttpProvider
{
    public const NAME = 'farazsms';

    public const URL = 'https://api.iranpayamak.com/ws/v1';

    public const TEMPLATES_NEED_SENDER = true;

    public const CALLS = true;

    public const CALLS_READ_CODES = true;

    protected const FAILURES = parent::FAILURES + ['insufficient-balance' => Failure::NoCredit];

    protected function text(Delivery $delivery): Result
    {
        return $this->call('/sms/simple', $delivery, [
            'text' => $delivery->text,
            'recipients' => [$delivery->to],
            'line_number' => $this->account['sender'],
            'number_format' => 'english',
        ]);
    }

    protected function template(Delivery $delivery): Result
    {
        return $this->call('/sms/pattern', $delivery, [
            'code' => $delivery->template,
            'attributes' => self::named($delivery),
            'recipient' => $delivery->to,
            'line_number' => $this->account['sender'],
            'number_format' => 'english',
        ]);
    }

    protected function voice(Delivery $delivery): Result
    {
        return $this->call('/voice-otp/send', $delivery, ['recipient' => $delivery->to, 'code' => $delivery->text]);
    }

    /** The same Idempotency-Key gets the first answer again, not a new message. */
    protected function confirm(Delivery $delivery): Result
    {
        return self::repeated(match (true) {
            $delivery->voice => $this->voice($delivery),
            $delivery->template === '' => $this->text($delivery),
            default => $this->template($delivery),
        });
    }

    /** @param array<string, mixed> $body */
    private function call(string $path, Delivery $delivery, array $body): Result
    {
        $answer = $this->post($path, $body, [
            'Api-Key' => $this->account['key'],
            'Idempotency-Key' => "payamak-$delivery->id",
        ]);
        if ($answer instanceof Result) {
            return $answer;
        }
        [$status, $body] = $answer;
        $state = $body['status'] ?? null;
        if ($status >= 300 || $state === 'error') {
            $result = $status < 300 ? Result::rejected('the provider refused the message') : self::fromStatus($status);
            $message = self::scalar($body['message'] ?? null);
            $reason = $message === '' ? $result->reason : self::answered($message, $status);

            return $result->outcome === Outcome::Unknown ? Result::unknown($reason) : self::reject($reason, $status);
        }

        $data = is_array($body['data'] ?? null) ? $body['data'] : [];
        $id = self::scalar($data['id'] ?? null);
        if ($state !== 'success' || $id === '') {
            return self::fromStatus($status);
        }
        $state = self::scalar($data['status'] ?? null);

        return in_array($state, ['rejected', 'insufficient-balance', 'cancelled', 'canceled'], true)
            ? self::reject("the message's status is $state", $state)
            : Result::sent($id);
    }

    public function status(string $id): DeliveryStatus|Result
    {
        $answer = $this->ask('/send_request/'.rawurlencode($id).'/items');
        if ($answer instanceof Result) {
            return $answer;
        }

        return match ($answer['data'][0]['status'] ?? null) {
            'not-started', 'in-queue' => DeliveryStatus::Pending,
            'sent' => DeliveryStatus::Sent,
            'delivered' => DeliveryStatus::Delivered,
            'delivery-failure' => DeliveryStatus::Undelivered,
            'blacklist' => DeliveryStatus::Blocked,
            'send-failure', 'system-error' => DeliveryStatus::Failed,
            default => DeliveryStatus::Unknown,
        };
    }

    public function credit(): Balance|Result
    {
        $answer = $this->ask('/account/balance');

        return $answer instanceof Result ? $answer : self::balance($answer['balanceamount'] ?? null, 'toman');
    }

    /** @return list<ReceivedMessage>|Result */
    public function received(): array|Result
    {
        $answer = $this->ask('/inbox', ['limit' => '100']);

        return $answer instanceof Result ? $answer : self::messages($answer['data'] ?? null, [
            // The provider writes the time's name this way.
            'from' => 'from', 'to' => 'to', 'text' => 'text', 'at' => 'recievedat',
        ]);
    }

    /**
     * @param  array<string, string>  $query
     * @return array<mixed>|Result The answer's data.
     */
    private function ask(string $path, array $query = []): array|Result
    {
        $answer = $this->get($path, $query, ['Api-Key' => $this->account['key']]);
        if ($answer instanceof Result) {
            return $answer;
        }
        [$status, $body] = $answer;
        $message = self::scalar($body['message'] ?? null);

        return match (true) {
            $status < 300 && ($body['status'] ?? null) === 'success' => is_array($body['data'] ?? null) ? $body['data'] : [],
            $message !== '' => self::reject(self::answered($message, $status), $status),
            default => self::fromStatus($status),
        };
    }
}
