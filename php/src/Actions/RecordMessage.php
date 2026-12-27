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
 * Stores a message with its result, and dispatches its event. The message is out by now, so a mistake here is only
 * reported: an exception would make the queue send the message again.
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
        if ($this->store) {
            try {
                // With its own savepoint, so a mistake here doesn't break a transaction that the message is sent in.
                DB::transaction(static fn () => DB::table(self::TABLE)->insert([
                    'to' => $to,
                    'text' => $message->template === '' ? $message->text : null,
                    'template' => $message->template === '' ? null : $message->template,
                    'vars' => $message->vars === [] ? null : json_encode($message->vars, JSON_UNESCAPED_UNICODE | JSON_UNESCAPED_SLASHES),
                    'status' => match (true) {
                        $result instanceof Receipt => 'sent',
                        $result instanceof SendFailed => 'failed',
                        default => 'unconfirmed',
                    },
                    'provider' => $result instanceof Receipt ? $result->provider : null,
                    'provider_id' => $result instanceof Receipt ? $result->id : null,
                    'error' => $result instanceof Receipt ? null : $result->getMessage(),
                    'created_at' => now('UTC')->format('Y-m-d H:i:s'),
                ] + ($message->voice ? ['voice' => true] : [])));
            } catch (Throwable $e) {
                report(new InvalidSettings("A text message couldn't be stored in ".self::TABLE.'. Publish the migrations with the tag payamak-migrations and run them, or set PAYAMAK_STORE=false.', 0, $e));
            }
        }

        try {
            event($result instanceof Receipt ? new MessageSent($to, $message, $result, $attempts) : new MessageFailed($to, $message, $result));
        } catch (Throwable $e) {
            report($e);
        }
    }
}
