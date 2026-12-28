<?php

namespace Negahi\Payamak\Actions;

use Negahi\Payamak\Failure;
use Negahi\Payamak\Outcome;
use Negahi\Payamak\Result;

/**
 * Counts the requests in a row that failed in the same way for all their numbers.
 *
 * @internal
 */
final class Streak
{
    private ?Result $last = null;

    private int $count = 0;

    /** @param non-empty-list<Result> $results */
    public function add(array $results): void
    {
        $patience = self::patience($results[0]);
        foreach ($results as $result) {
            if (! in_array($result->outcome, [Outcome::Rejected, Outcome::Unknown], true) || self::patience($result) !== $patience) {
                $this->last = null;

                return;
            }
        }
        $this->count = $this->last !== null && self::patience($this->last) === $patience ? $this->count + 1 : 1;
        $this->last = $results[0];
    }

    /** The result of the numbers that the provider doesn't get anymore. It is null while the provider is worth another request. */
    public function untried(): ?Result
    {
        if ($this->last === null || $this->count < self::patience($this->last)) {
            return null;
        }
        if (self::patience($this->last) === 1) {
            // The reason is the account's, so it is true for every number.
            return $this->last;
        }

        return Result::rejected(
            "not tried, because the provider failed for the numbers before this one: {$this->last->reason}",
            // This number certainly wasn't sent, even when the answers for the others never came.
            $this->last->outcome === Outcome::Unknown ? Failure::Unreachable : $this->last->failure ?? Failure::Rejected,
        );
    }

    /** How many requests in a row can fail in this way before the provider is the problem, and not the numbers. */
    private static function patience(Result $result): int
    {
        return match ($result->failure) {
            Failure::NoCredit, Failure::InvalidKey => 1,
            Failure::NoAnswer, Failure::Unreachable, null => 3,
            Failure::RateLimited => 5,
            // Some providers have one code for a number that they don't send to and for a line that is off.
            default => 20,
        };
    }
}
