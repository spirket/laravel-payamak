<?php

namespace Negahi\Payamak\Http;

use Illuminate\Http\Response;
use Negahi\Payamak\Queries\LatestMessages;

/**
 * Shows the newest messages at /payamak.
 *
 * @internal
 */
final class Inbox
{
    public function __invoke(LatestMessages $messages): Response
    {
        return response()->view('payamak::inbox', ['messages' => $messages->get(50)])->header('Cache-Control', 'no-store');
    }
}
