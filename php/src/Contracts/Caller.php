<?php

namespace Negahi\Payamak\Contracts;

use Negahi\Payamak\Delivery;
use Negahi\Payamak\Result;

/** A provider that can also make voice calls. Without it, a call skips the provider. */
interface Caller extends Provider
{
    /** Reads the text or the template to the person who answers. An exception counts as Result::unknown(). */
    public function call(Delivery $delivery): Result;
}
