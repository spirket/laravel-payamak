<?php

namespace Negahi\Payamak\Providers;

use Negahi\Payamak\Delivery;
use Negahi\Payamak\Result;

/**
 * @internal
 *
 * @see https://msgway.com/doc
 */
final class MsgWay extends HttpProvider
{
    public const NAME = 'msgway';

    public const URL = 'https://api.msgway.com';

    public const TEXTS = false;

    public const NUMERIC_TEMPLATES = true;

    public const POSITIONAL = true;

    public const CALLS = true;

    public const CALLS_WITH_TEMPLATES = true;

    protected function text(Delivery $delivery): Result
    {
        return Result::rejected('msgway sends only templates');
    }

    protected function voice(Delivery $delivery): Result
    {
        return $this->template($delivery);
    }

    protected function template(Delivery $delivery): Result
    {
        $body = [
            'mobile' => '+98'.substr($delivery->to, 1),
            'method' => $delivery->voice ? 'ivr' : 'sms',
            'templateID' => (int) $delivery->template,
        ];
        // A login code has its own field. The other values go by their order.
        foreach ($delivery->params as $param) {
            if ($param['name'] === 'code') {
                $body['code'] = $param['value'];
            } else {
                $body['params'][] = $param['value'];
            }
        }

        $answer = $this->post('/send', $body, ['apiKey' => $this->account['key']]);
        if ($answer instanceof Result) {
            return $answer;
        }
        [$status, $body] = $answer;
        $id = self::scalar($body['referenceid'] ?? null);
        $state = $body['status'] ?? null;
        if ($state === 'success' && $id !== '') {
            return Result::sent($id);
        }
        $error = $body['error'] ?? null;
        if ($state !== 'error' || ! is_array($error)) {
            return self::fromStatus($status);
        }
        $code = self::scalar($error['code'] ?? null);
        $reason = self::answered($error['message'] ?? '', is_numeric($code) ? (int) $code : $status);

        return $status < 500 ? Result::rejected($reason) : Result::unknown($reason);
    }
}
