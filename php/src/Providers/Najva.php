<?php

namespace Negahi\Payamak\Providers;

use Negahi\Payamak\Balance;
use Negahi\Payamak\Delivery;
use Negahi\Payamak\Result;

/**
 * @internal
 *
 * Najva's API is Kavenegar's, but it reads the values from the address, and it takes one space less in token10.
 *
 * @see https://developers.najva.com/
 */
final class Najva extends Kavenegar
{
    public const NAME = 'najva';

    public const URL = 'https://sms.najva.com/v1';

    public const TEMPLATES_NEED_SENDER = true;

    /** The documentation has no limit. The numbers are in the address, so it can't be long. */
    public const AT_ONCE = 100;

    public const CALLS = false;

    protected const SPACES = ['token' => 0, 'token2' => 0, 'token3' => 0, 'token10' => 4, 'token20' => 8];

    /** A repeated request would send the message again. */
    protected function confirm(Delivery $delivery): Result
    {
        return Result::unknown('');
    }

    protected function call(array $deliveries, string $path, array $form): array
    {
        unset($form['localid']);
        if ($this->account['sender'] !== '') {
            $form['sender'] = $this->account['sender'];
        }

        return $this->read($deliveries, $this->post('/'.rawurlencode($this->account['key']).$path.'?'.http_build_query($form), [], form: true));
    }

    public function credit(): Balance|Result
    {
        $answer = self::entries($this->get('/'.rawurlencode($this->account['key']).'/balance.json'));

        return $answer instanceof Result ? $answer : self::balance($answer['balance'] ?? null, '');
    }

    protected function ask(string $path, array $form = []): array|Result
    {
        return self::entries($this->post('/'.rawurlencode($this->account['key']).$path.'?'.http_build_query($form), [], form: true));
    }
}
