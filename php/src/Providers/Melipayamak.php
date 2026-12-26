<?php

namespace Negahi\Payamak\Providers;

/**
 * @internal
 *
 * @see https://www.melipayamak.com/api/
 */
final class Melipayamak extends PayamakPanel
{
    public const NAME = 'melipayamak';

    protected const BLACKLIST_CODE = true;
}
