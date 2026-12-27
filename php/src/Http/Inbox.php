<?php

namespace Negahi\Payamak\Http;

use Illuminate\Http\JsonResponse;
use Negahi\Payamak\Queries\LatestMessages;
use stdClass;

/**
 * Answers with the newest stored messages in JSON. The package adds no route for it, so the application chooses the address
 * and who can open it: the messages can have login codes.
 */
final class Inbox
{
    public function __invoke(LatestMessages $messages): JsonResponse
    {
        return new JsonResponse(
            ['data' => $messages->get(50)->map(self::message(...))],
            headers: ['Cache-Control' => 'no-store'],
            options: JSON_UNESCAPED_UNICODE | JSON_UNESCAPED_SLASHES,
        );
    }

    /** @return array<string, mixed> */
    private static function message(stdClass $row): array
    {
        return [
            'id' => (int) $row->id,
            'to' => $row->to,
            'text' => $row->text,
            'template' => $row->template,
            'vars' => $row->vars === null ? null : json_decode($row->vars),
            'voice' => (bool) ($row->voice ?? false),
            'status' => $row->status,
            'provider' => $row->provider,
            'provider_id' => $row->provider_id,
            'error' => $row->error,
            'created_at' => str_replace(' ', 'T', substr($row->created_at, 0, 19)).'Z',
        ];
    }
}
