<?php

namespace Negahi\Payamak\Testing;

use Closure;
use Negahi\Payamak\Balance;
use Negahi\Payamak\Delivery;
use Negahi\Payamak\DeliveryStatus;
use Negahi\Payamak\Exceptions\RequestFailed;
use Negahi\Payamak\Failure;
use Negahi\Payamak\Message;
use Negahi\Payamak\ReceivedMessage;
use Negahi\Payamak\Result;
use PHPUnit\Framework\Assert;

/**
 * Records messages in a test, in place of sending them. A message still fails when its number or its template is wrong.
 */
final class PayamakFake
{
    private const ALL = '*';

    /** @var list<SentMessage> */
    private array $sent = [];

    /** @var array<string, Result> */
    private array $answers = [];

    private DeliveryStatus $status = DeliveryStatus::Delivered;

    private ?Balance $balance = null;

    /** @var list<ReceivedMessage> */
    private array $received = [];

    /** @internal */
    public function answer(string $provider, Delivery $delivery, Message $message): Result
    {
        $answer = $this->answers[$provider] ?? $this->answers[self::ALL] ?? null;
        if ($answer !== null) {
            return $answer;
        }
        $this->sent[] = new SentMessage($provider, $delivery->to, $message, $delivery->at);

        return Result::sent((string) $delivery->id);
    }

    /** Makes these providers reject messages, or every provider when there are none. Failover then goes on to the next one. */
    public function fail(string ...$providers): self
    {
        return $this->set(Result::rejected("the test's provider failed"), $providers);
    }

    /** Makes these providers reject messages for this reason, such as Failure::NoCredit, or every provider when there are none. */
    public function failWith(Failure $failure, string ...$providers): self
    {
        return $this->set(match ($failure) {
            Failure::Refused => Result::refused("the test's provider refused the number"),
            Failure::NoAnswer => Result::unknown("the test's provider didn't answer"),
            default => Result::rejected("the test's provider failed", $failure),
        }, $providers);
    }

    /** Makes these providers answer that the number is the problem. */
    public function refuse(string ...$providers): self
    {
        return $this->set(Result::refused("the test's provider refused the number"), $providers);
    }

    /** Makes these providers take messages without an answer, as in a timeout. */
    public function loseAnswer(string ...$providers): self
    {
        return $this->set(Result::unknown("the test's provider didn't answer"), $providers);
    }

    /** Makes every provider accept messages again. */
    public function work(): self
    {
        $this->answers = [];

        return $this;
    }

    /** Makes Payamak::status() answer this for every message. It answers Delivered otherwise. */
    public function reportAs(DeliveryStatus $status): self
    {
        $this->status = $status;

        return $this;
    }

    /** Makes Payamak::credit() answer this for every provider. */
    public function setCredit(Balance $balance): self
    {
        $this->balance = $balance;

        return $this;
    }

    /** Makes Payamak::received() answer these messages, once. */
    public function receive(ReceivedMessage ...$messages): self
    {
        array_push($this->received, ...array_values($messages));

        return $this;
    }

    /** @internal */
    public function status(string $provider): DeliveryStatus
    {
        $this->check($provider);

        return $this->status;
    }

    /** @internal */
    public function credit(string $provider): Balance
    {
        $this->check($provider);

        return $this->balance ?? new Balance(0);
    }

    /**
     * @internal
     *
     * @return list<ReceivedMessage>
     */
    public function received(string $provider): array
    {
        $this->check($provider);
        $received = $this->received;
        $this->received = [];

        return $received;
    }

    private function check(string $provider): void
    {
        $answer = $this->answers[$provider] ?? $this->answers[self::ALL] ?? null;
        if ($answer !== null) {
            throw new RequestFailed($provider, $answer->reason, $answer->failure ?? Failure::NoAnswer);
        }
    }

    /** @return list<SentMessage> The accepted messages, in order. */
    public function sent(): array
    {
        return $this->sent;
    }

    /** @param (Closure(SentMessage): bool)|null $matches */
    public function assertSent(?Closure $matches = null): self
    {
        $matching = array_filter($this->sent, $matches ?? static fn (): bool => true);
        Assert::assertNotEmpty($matching, 'No text message matches. The application sent '.$this->describe());

        return $this;
    }

    public function assertSentCount(int $count): self
    {
        Assert::assertCount($count, $this->sent, 'The application sent '.$this->describe());

        return $this;
    }

    public function assertNothingSent(): self
    {
        return $this->assertSentCount(0);
    }

    /** @param array<string> $providers */
    private function set(Result $answer, array $providers): self
    {
        foreach ($providers ?: [self::ALL] as $name) {
            $this->answers[$name] = $answer;
        }

        return $this;
    }

    private function describe(): string
    {
        $messages = array_map(
            static fn (SentMessage $sent): string => "$sent->to through $sent->provider: ".($sent->message->template ?: $sent->message->text),
            $this->sent,
        );

        return $messages === [] ? 'nothing.' : implode('; ', $messages).'.';
    }
}
