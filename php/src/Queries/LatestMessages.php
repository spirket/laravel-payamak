<?php

namespace Negahi\Payamak\Queries;

use Illuminate\Support\Collection;
use Illuminate\Support\Facades\DB;
use Negahi\Payamak\Actions\RecordMessage;
use stdClass;

/**
 * Reads the newest stored messages.
 *
 * @internal
 */
final class LatestMessages
{
    /** @return Collection<int, stdClass> */
    public function get(int $limit): Collection
    {
        return DB::table(RecordMessage::TABLE)->orderByDesc('id')->limit($limit)->get();
    }
}
