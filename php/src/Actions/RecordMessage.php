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

    /** @var list<array{string, Message, Receipt|SendFailed|SendUnconfirmed, list<Attempt>}> */
    private array $waiting = [];

    /** When the first waiting message came. */
    private int $since = 0;

    /** How many rows in a row weren't stored. */
    private int $failed = 0;

    /** How many rows weren't stored after the one that was reported. */
    private int $unreported = 0;

    private ?Throwable $error = null;

    public function __construct(private readonly bool $store) {}

    /**
     * Keeps a message until there are a hundred, or a second has passed. A long list can stop in the middle, such as when a
     * deploy kills the worker, and what was sent until then must be known.
     *
     * @param  list<Attempt>  $attempts  The providers that failed before the receipt's.
     */
    public function add(string $to, Message $message, Receipt|SendFailed|SendUnconfirmed $result, array $attempts = []): void
    {
        if ($this->waiting === []) {
            $this->since = hrtime(true);
        }
        $this->waiting[] = [$to, $message, $result, $attempts];
        if (count($this->waiting) === 100 || hrtime(true) - $this->since >= 1e9) {
            $this->flush();
        }
    }

    /** Records the messages that still wait. */
    public function finish(): void
    {
        $this->flush();
        if ($this->unreported > 0) {
            $this->report("$this->unreported more text messages");
        }
    }

    private function flush(): void
    {
        $records = $this->waiting;
        $this->waiting = [];
        if ($this->store && $records !== []) {
            $this->storeAll($records);
        }

        foreach ($records as [$to, $message, $result, $attempts]) {
            try {
                event($result instanceof Receipt ? new MessageSent($to, $message, $result, $attempts) : new MessageFailed($to, $message, $result));
            } catch (Throwable $e) {
                report($e);
            }
        }
    }

    /**
     * Stores the messages together, or one by one when the database refuses one of them. After three refused rows in a row,
     * the table is the problem, so the rest aren't tried one by one. Only the first mistake has its own report.
     *
     * @param  non-empty-list<array{string, Message, Receipt|SendFailed|SendUnconfirmed, list<Attempt>}>  $records
     */
    private function storeAll(array $records): void
    {
        $error = $this->store($records);
        if ($error === null) {
            $this->failed = 0;

            return;
        }
        foreach ($records as $i => $one) {
            if (count($records) > 1) {
                if ($this->failed >= 3) {
                    $this->unreported += count($records) - $i;

                    return;
                }
                $error = $this->store([$one]);
            }
            if ($error === null) {
                $this->failed = 0;

                continue;
            }
            $this->failed++;
            if ($this->error !== null) {
                $this->unreported++;
            }
            $isFirst = $this->error === null;
            $this->error = $error;
            if ($isFirst) {
                $this->report('A text message');
            }
        }
    }

    private function report(string $what): void
    {
        report(new InvalidSettings("$what couldn't be stored in ".self::TABLE.'. Publish the migrations with the tag payamak-migrations and run them, or set PAYAMAK_STORE=false.', 0, $this->error));
    }

    /**
     * Adds a row for each number, in one query, and returns the mistake if there is one.
     *
     * @param  list<array{string, Message, Receipt|SendFailed|SendUnconfirmed, list<Attempt>}>  $records
     */
    private function store(array $records): ?Throwable
    {
        try {
            $rows = array_map(static fn (array $one): array => self::row($one[0], $one[1], $one[2]), $records);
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
