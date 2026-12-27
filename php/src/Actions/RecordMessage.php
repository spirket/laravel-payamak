<?php

namespace Negahi\Payamak\Actions;

use Illuminate\Support\Facades\DB;
use Negahi\Payamak\Attempt;
use Negahi\Payamak\Events\MessageFailed;
use Negahi\Payamak\Events\MessageSent;
use Negahi\Payamak\Exceptions\InvalidSettings;
use Negahi\Payamak\Exceptions\SendFailed;
use Negahi\Payamak\Exceptions\SendUnconfirmed;
use Negahi\Payamak\Message;
use Negahi\Payamak\Receipt;
use Throwable;

/**
 * Stores messages with their results, and dispatches the event of each. They are out by now, so a mistake here is only
 * reported: an exception would make the queue send them again.
 *
 * @internal
 */
final class RecordMessage
{
    public const TABLE = 'payamak_messages';

    public function __construct(private readonly bool $store) {}

    /** @param list<Attempt> $attempts The providers that failed before the receipt's. */
    public function handle(string $to, Message $message, Receipt|SendFailed|SendUnconfirmed $result, array $attempts = []): void
    {
        $this->handleEach($message, [[$to, $result, $attempts]]);
    }

    /** @param list<array{string, Receipt|SendFailed|SendUnconfirmed, list<Attempt>}> $results What became of the message for each number. */
    public function handleEach(Message $message, array $results): void
    {
        foreach ($this->store ? array_chunk($results, 100) : [] as $some) {
            $error = $this->store($message, $some);
            if ($error === null) {
                continue;
            }
            // One row that the database refuses must not lose the others.
            foreach ($some as $one) {
                $error = count($some) === 1 ? $error : $this->store($message, [$one]);
                if ($error !== null) {
                    report(new InvalidSettings("A text message couldn't be stored in ".self::TABLE.'. Publish the migrations with the tag payamak-migrations and run them, or set PAYAMAK_STORE=false.', 0, $error));
                }
            }
        }

        foreach ($results as [$to, $result, $attempts]) {
            try {
                event($result instanceof Receipt ? new MessageSent($to, $message, $result, $attempts) : new MessageFailed($to, $message, $result));
            } catch (Throwable $e) {
                report($e);
            }
        }
    }

    /**
     * Adds a row for each number, in one query, and returns the mistake if there is one.
     *
     * @param  list<array{string, Receipt|SendFailed|SendUnconfirmed, list<Attempt>}>  $results
     */
    private function store(Message $message, array $results): ?Throwable
    {
        try {
            $rows = array_map(static fn (array $one): array => self::row($one[0], $message, $one[1]), $results);
            // With its own savepoint, so a mistake here doesn't break a transaction that the message is sent in.
            DB::transaction(static fn () => DB::table(self::TABLE)->insert($rows));
        } catch (Throwable $e) {
            return $e;
        }

        return null;
    }

    /** @return array<string, string|bool|null> */
    private static function row(string $to, Message $message, Receipt|SendFailed|SendUnconfirmed $result): array
    {
        return [
            'to' => $to,
            'text' => $message->template === '' ? $message->text : null,
            'template' => $message->template === '' ? null : $message->template,
            'vars' => $message->vars === [] ? null : (string) json_encode($message->vars, JSON_UNESCAPED_UNICODE | JSON_UNESCAPED_SLASHES),
            'status' => match (true) {
                $result instanceof Receipt => 'sent',
                $result instanceof SendFailed => 'failed',
                default => 'unconfirmed',
            },
            'provider' => $result instanceof Receipt ? $result->provider : null,
            'provider_id' => $result instanceof Receipt ? $result->id : null,
            'error' => $result instanceof Receipt ? null : $result->getMessage(),
            'created_at' => now('UTC')->format('Y-m-d H:i:s'),
        ] + ($message->voice ? ['voice' => true] : []);
    }
}
