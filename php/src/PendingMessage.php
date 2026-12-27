<?php

namespace Negahi\Payamak;

use DateTimeImmutable;
use DateTimeInterface;
use Negahi\Payamak\Exceptions\InvalidMessage;
use Negahi\Payamak\Exceptions\InvalidSettings;
use Negahi\Payamak\Exceptions\SendFailed;
use Negahi\Payamak\Exceptions\SendUnconfirmed;

/** A message that has a number and no content yet. */
final class PendingMessage
{
    private ?string $provider = null;

    /** @var list<string>|null */
    private ?array $failover = null;

    private ?bool $allowDuplicates = null;

    private ?DateTimeImmutable $at = null;

    /** @param list<string> $numbers */
    public function __construct(private readonly PayamakManager $manager, private readonly array $numbers) {}

    /** Sends the message through this provider first. The failover providers still follow. */
    public function via(string $provider): self
    {
        $this->provider = $provider;

        return $this;
    }

    /** Sets the providers to try after the first one, for this message. Without any, failover is off. */
    public function failover(string ...$providers): self
    {
        $this->failover = array_values($providers);

        return $this;
    }

    /** Whether the next provider is tried even when the message may have been sent already. */
    public function allowDuplicates(bool $allow = true): self
    {
        $this->allowDuplicates = $allow;

        return $this;
    }

    /**
     * Makes the provider keep the message until this time. Only text can wait, and providers that can't keep it are
     * skipped. It is sent to the provider now, and this package can't take it back.
     */
    public function at(DateTimeInterface $time): self
    {
        $this->at = DateTimeImmutable::createFromInterface($time);

        return $this;
    }

    /**
     * Sends text and returns once a provider accepts it.
     *
     * @throws InvalidMessage
     * @throws InvalidSettings
     * @throws SendFailed
     * @throws SendUnconfirmed
     */
    public function send(string $text): Receipt
    {
        return $this->deliver(Message::text($text));
    }

    /**
     * Sends one text to all the numbers, and returns a result for each in their order. A number that is there twice gets
     * one message. Providers that take many numbers get them in one request, and the others get one request for each
     * number, so send a long list from a queued job. With failover on, the next provider gets only the numbers that a
     * provider didn't send to.
     *
     * @return list<SendResult>
     *
     * @throws InvalidMessage Such as for a wrong number. Then nothing was sent.
     * @throws InvalidSettings
     */
    public function sendEach(string $text): array
    {
        return $this->manager->deliverEach($this->numbers, $this->message(Message::text($text)), $this->failover, $this->allowDuplicates, at: $this->at);
    }

    /**
     * Sends the template that config/payamak.php has under this name. A name that isn't there goes to the first provider
     * as it is, as the template's own name or number.
     *
     * @param  array<string, string|int>  $vars
     *
     * @throws InvalidMessage
     * @throws InvalidSettings
     * @throws SendFailed
     * @throws SendUnconfirmed
     */
    public function template(string $name, array $vars = []): Receipt
    {
        return $this->deliver(Message::template($name, $vars));
    }

    /**
     * Calls the number and reads the text to the person who answers. Providers that can't make the call are skipped: some
     * have no voice calls, and some read only a code, such as "1234". It returns once a provider accepts the call, not
     * once someone answers it.
     *
     * @throws InvalidMessage
     * @throws InvalidSettings
     * @throws SendFailed
     * @throws SendUnconfirmed
     */
    public function call(string $text): Receipt
    {
        return $this->deliver(Message::call($text));
    }

    /**
     * Calls the number and reads a template of template().
     *
     * @param  array<string, string|int>  $vars
     *
     * @throws InvalidMessage
     * @throws InvalidSettings
     * @throws SendFailed
     * @throws SendUnconfirmed
     */
    public function callTemplate(string $name, array $vars = []): Receipt
    {
        return $this->deliver(Message::callTemplate($name, $vars));
    }

    private function deliver(Message $message): Receipt
    {
        if (count($this->numbers) !== 1) {
            throw new InvalidMessage('A message goes to one number, and only sendEach() sends a text to more.');
        }

        return $this->manager->deliver($this->numbers[0], $this->message($message), $this->failover, $this->allowDuplicates, at: $this->at);
    }

    private function message(Message $message): Message
    {
        return $this->provider === null ? $message : $message->via($this->provider);
    }
}
