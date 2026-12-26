<?php

namespace Negahi\Payamak\Contracts;

use Negahi\Payamak\Delivery;
use Negahi\Payamak\Result;

/** Sends messages through one service. Add your own with Payamak::extend(). */
interface Provider
{
    /** An exception counts as Result::unknown(). */
    public function send(Delivery $delivery): Result;
}
