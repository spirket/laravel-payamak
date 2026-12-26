<?php

namespace Negahi\Payamak;

use Illuminate\Http\Response;
use Illuminate\Support\Facades\DB;

/**
 * Shows the newest messages at /payamak.
 *
 * @internal
 */
final class Inbox
{
    public function __invoke(): Response
    {
        $messages = DB::table(PayamakManager::TABLE)->orderByDesc('id')->limit(50)->get();

        return response()->view('payamak::inbox', ['messages' => $messages])->header('Cache-Control', 'no-store');
    }
}
