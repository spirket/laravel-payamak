<?php

namespace Negahi\Payamak\Providers;

use Illuminate\Http\Client\PendingRequest;
use Negahi\Payamak\Delivery;
use Negahi\Payamak\Result;

/**
 * @internal
 *
 * @see https://www.melipayamak.com/api/
 */
final class Melipayamak extends PayamakPanel
{
    public const NAME = 'melipayamak';

    public const CALL_URL = 'https://api.payamak-panel.com/post/Voice.asmx';

    public const CALLS = true;

    protected const BLACKLIST_CODE = true;

    /** @see https://www.melipayamak.com/api/sendspeechtext/ */
    protected function voice(Delivery $delivery): Result
    {
        $response = $this->exchange(fn (PendingRequest $request) => $request->asForm()->post($this->url.'/SendSpeechText', [
            'username' => $this->account['username'],
            'password' => $this->account['key'],
            'text' => $delivery->text,
            'to' => $delivery->to,
        ]));
        if ($response instanceof Result) {
            return $response;
        }
        // The answer is XML with one value: <string xmlns="...">123</string>
        if ($response->status() !== 200 || ! preg_match('/<string\b[^>]*>([^<]*)<\/string>/', $response->body(), $match)) {
            return self::fromStatus($response->status());
        }

        $value = trim($match[1]);
        $isNumber = preg_match('/^-?\d+$/D', $value) === 1;
        $code = (int) $value;
        $known = $isNumber && isset(self::CODES[$code]);
        $reason = $known ? self::answered(self::CODES[$code], $code) : "code $value";

        return match (true) {
            $isNumber && ($code === 1 || strlen($value) >= 10) => Result::sent($value),
            ! $known => Result::unknown($reason),
            $code === 18 => Result::refused($reason),
            default => self::reject($reason, $code),
        };
    }
}
