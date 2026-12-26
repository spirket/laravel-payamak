<?php

namespace Negahi\Payamak;

use Negahi\Payamak\Exceptions\InvalidMessage;

/** @internal */
final class Number
{
    private const DIGITS = [
        '۰' => '0', '۱' => '1', '۲' => '2', '۳' => '3', '۴' => '4', '۵' => '5', '۶' => '6', '۷' => '7', '۸' => '8', '۹' => '9',
        '٠' => '0', '١' => '1', '٢' => '2', '٣' => '3', '٤' => '4', '٥' => '5', '٦' => '6', '٧' => '7', '٨' => '8', '٩' => '9',
    ];

    /** Writes an Iranian mobile number as 09121234567. */
    public static function normalize(string $number): string
    {
        $digits = preg_replace('/[ \-.()\x{a0}\x{200c}\x{200e}\x{200f}\x{202a}-\x{202c}\x{2066}\x{2067}\x{2069}]/u', '', strtr($number, self::DIGITS));
        if (! preg_match('/^(?:\+98|0098|98|0)?(9[0-9]{9})$/D', $digits ?? '', $match)) {
            throw new InvalidMessage("\"$number\" isn't an Iranian mobile number, such as 09121234567.");
        }

        return '0'.$match[1];
    }
}
