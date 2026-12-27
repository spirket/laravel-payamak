<?php

namespace Negahi\Payamak\Providers;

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

    public const CALLS = false;

    protected const SPACES = ['token' => 0, 'token2' => 0, 'token3' => 0, 'token10' => 4, 'token20' => 8];

    /** A repeated request would send the message again. */
    protected function confirm(Delivery $delivery): Result
    {
        return Result::unknown('');
    }

    protected function call(string $path, array $form): Result
    {
        unset($form['localid']);
        if ($this->account['sender'] !== '') {
            $form['sender'] = $this->account['sender'];
        }

        return $this->read($this->post('/'.rawurlencode($this->account['key']).$path.'?'.http_build_query($form), [], form: true));
    }
}
