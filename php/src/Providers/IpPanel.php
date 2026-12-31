<?php

namespace Negahi\Payamak\Providers;

use DateTimeZone;
use Negahi\Payamak\Balance;
use Negahi\Payamak\Delivery;
use Negahi\Payamak\DeliveryStatus;
use Negahi\Payamak\ReceivedMessage;
use Negahi\Payamak\Result;

/**
 * @internal
 *
 * @see https://ippanelcom.github.io/Edge-Document/
 */
final class IpPanel extends HttpProvider
{
    public const NAME = 'ippanel';

    public const URL = 'https://edge.ippanel.com/v1';

    public const TEMPLATES_NEED_SENDER = true;

    public const SCHEDULES = true;

    public const CALLS = true;

    public const CALLS_READ_CODES = true;

    protected function text(Delivery $delivery): Result
    {
        $body = [
            'sending_type' => 'webservice',
            'from_number' => $this->account['sender'],
            'message' => $delivery->text,
            'params' => ['recipients' => ['+98'.substr($delivery->to, 1)]],
        ];
        if ($delivery->at !== null) {
            $body['send_time'] = $delivery->at->setTimezone(new DateTimeZone('UTC'))->format('Y-m-d H:i:s');
        }

        return $this->call($body);
    }

    protected function template(Delivery $delivery): Result
    {
        return $this->call([
            'sending_type' => 'pattern',
            'from_number' => $this->account['sender'],
            'code' => $delivery->template,
            'recipients' => ['+98'.substr($delivery->to, 1)],
            'params' => self::named($delivery),
        ]);
    }

    protected function voice(Delivery $delivery): Result
    {
        return $this->call([
            'sending_type' => 'votp',
            'message' => $delivery->text,
            'params' => ['recipients' => ['+98'.substr($delivery->to, 1)]],
        ]);
    }

    /** @param array<string, mixed> $body */
    private function call(array $body): Result
    {
        $answer = $this->post('/api/send', $body, ['Authorization' => $this->account['key']]);
        if ($answer instanceof Result) {
            return $answer;
        }
        [$status, $body] = $answer;
        $accepted = $body['meta']['status'] ?? null;
        if (! is_bool($accepted)) {
            return self::fromStatus($status);
        }
        if (! $accepted) {
            $reason = self::answered($body['meta']['message'] ?? '', $status);

            return $status < 500 ? self::reject($reason, $status) : Result::unknown($reason);
        }
        $ids = $body['data']['message_outbox_ids'] ?? null;
        $id = self::scalar(is_array($ids) ? $ids[0] ?? null : null);

        return $id === '' ? self::fromStatus($status) : Result::sent($id);
    }

    public function status(string $id): DeliveryStatus|Result
    {
        $answer = $this->ask($this->get('/api/report/recipients', ['bulk_id' => $id], ['Authorization' => $this->account['key']]));
        if ($answer instanceof Result) {
            return $answer;
        }
        if ($answer === []) {
            return DeliveryStatus::Unknown;
        }

        return match (self::scalar($answer[0]['message_status'] ?? null)) {
            '' => DeliveryStatus::Pending,
            '0', '1' => DeliveryStatus::Sent,
            '2' => DeliveryStatus::Delivered,
            '3' => DeliveryStatus::Undelivered,
            '4' => DeliveryStatus::Blocked,
            default => DeliveryStatus::Unknown,
        };
    }

    public function credit(): Balance|Result
    {
        $answer = $this->ask($this->get('/api/payment/credit/mine', headers: ['Authorization' => $this->account['key']]));

        return $answer instanceof Result ? $answer : self::balance($answer['credit'] ?? null, '');
    }

    /** @return list<ReceivedMessage>|Result */
    public function received(): array|Result
    {
        $answer = $this->ask($this->post('/api/report/messages-inbox', ['page' => 1, 'per_page' => 100], ['Authorization' => $this->account['key']]));

        return $answer instanceof Result ? $answer : self::messages($answer, [
            'id' => 'messages_inbox_id', 'from' => 'from', 'to' => 'number', 'text' => 'message', 'at' => 'time',
        ]);
    }

    /**
     * @param  array{int, array<mixed>}|Result  $answer
     * @return array<mixed>|Result The answer's data.
     */
    private function ask(array|Result $answer): array|Result
    {
        if ($answer instanceof Result) {
            return $answer;
        }
        [$status, $body] = $answer;

        return match (true) {
            ! is_bool($body['meta']['status'] ?? null) => self::fromStatus($status),
            ! $body['meta']['status'] => self::reject(self::answered($body['meta']['message'] ?? '', $status), $status),
            default => is_array($body['data'] ?? null) ? $body['data'] : [],
        };
    }
}
