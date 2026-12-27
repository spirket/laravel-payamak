<?php

namespace Negahi\Payamak\Providers;

use Negahi\Payamak\Delivery;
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

    public const CALLS = true;

    public const CALLS_READ_CODES = true;

    protected function text(Delivery $delivery): Result
    {
        return $this->call([
            'sending_type' => 'webservice',
            'from_number' => $this->account['sender'],
            'message' => $delivery->text,
            'params' => ['recipients' => ['+98'.substr($delivery->to, 1)]],
        ]);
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
        $meta = $body['meta'] ?? null;
        if (! is_array($meta)) {
            return self::fromStatus($status);
        }
        if (($meta['status'] ?? false) !== true) {
            $reason = self::answered($meta['message'] ?? '', $status);

            return $status < 500 ? Result::rejected($reason) : Result::unknown($reason);
        }
        $id = self::scalar($body['data']['message_outbox_ids'][0] ?? null);

        return $id === '' ? self::fromStatus($status) : Result::sent($id);
    }
}
