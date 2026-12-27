<?php

namespace Negahi\Payamak;

use Closure;
use DateTimeImmutable;
use Illuminate\Container\Container;
use Illuminate\Contracts\Foundation\Application;
use Negahi\Payamak\Actions\AlertLowCredit;
use Negahi\Payamak\Actions\SendMessage;
use Negahi\Payamak\Contracts\Provider;
use Negahi\Payamak\Exceptions\InvalidSettings;
use Negahi\Payamak\Exceptions\RequestFailed;
use Negahi\Payamak\Queries\AskProvider;
use Negahi\Payamak\Testing\PayamakFake;

/** Sends the application's messages. Use it through the Payamak facade. */
final class PayamakManager
{
    /** @var array<string, Closure(Application): Provider> */
    private array $custom = [];

    /** @var (Closure(string): ?array<string, array{id?: string|int, params?: list<string>, text?: string}>)|null */
    private ?Closure $findTemplate = null;

    /** @var (Closure(): ?iterable<array{provider: string, username?: ?string, key?: ?string, sender?: ?string, url?: ?string, low_credit?: int|string|null, disabled?: bool}>)|null */
    private ?Closure $findAccounts = null;

    private ?PayamakFake $fake = null;

    /**
     * Starts a message to an Iranian mobile number. It can have Persian digits, spaces, and +98. With more than one number,
     * use sendEach().
     */
    public function to(string ...$numbers): PendingMessage
    {
        return new PendingMessage($this, array_values($numbers));
    }

    /**
     * Adds your own provider. Failover, templates, and tests treat it like the included ones.
     *
     * @param  Closure(Application): Provider  $make
     */
    public function extend(string $name, Closure $make): self
    {
        if ($name === '' || $name === Settings::FAKE || isset(Settings::PROVIDERS[$name])) {
            throw new InvalidSettings("Your own provider can't have the name \"$name\".");
        }
        $this->custom[$name] = $make;

        return $this;
    }

    /**
     * Finds your accounts in the application, such as in a table that an admin can change. The first one sends the
     * messages, and the next ones are for failover, in their order. An account with "disabled" is skipped. It is asked once
     * in each operation, and the package never keeps the answer, so a change works at once under Octane and in a queue
     * worker too. When it finds none, the accounts, the provider, and the failover come from config/payamak.php.
     *
     * @param  Closure(): ?iterable<array{provider: string, username?: ?string, key?: ?string, sender?: ?string, url?: ?string, low_credit?: int|string|null, disabled?: bool}>  $find
     */
    public function accountsUsing(Closure $find): self
    {
        $this->findAccounts = $find;

        return $this;
    }

    /**
     * Finds a template by your name for it, such as in a table that an admin can change. It returns the versions by
     * provider, as in config/payamak.php. It is asked for each message with a template, so cache its answer. When it finds
     * none, the template comes from config/payamak.php.
     *
     * @param  Closure(string): ?array<string, array{id?: string|int, params?: list<string>, text?: string}>  $find
     */
    public function findTemplatesUsing(Closure $find): self
    {
        $this->findTemplate = $find;

        return $this;
    }

    /**
     * Asks a message's provider what became of it.
     *
     * @throws InvalidSettings When the provider has no reports.
     * @throws RequestFailed
     */
    public function status(Receipt $receipt): DeliveryStatus
    {
        return $this->ask()->status($receipt);
    }

    /**
     * Asks a provider what is left in your account.
     *
     * @throws InvalidSettings When the provider can't tell.
     * @throws RequestFailed
     */
    public function credit(string $provider): Balance
    {
        return $this->ask()->credit($provider);
    }

    /**
     * Asks every provider with an account for its credit: the default one, the failover providers, and then the others that
     * have a key. A provider that can't be asked has an error, and the others still have their credit.
     *
     * @return list<ProviderCredit>
     */
    public function credits(): array
    {
        return $this->ask()->credits();
    }

    /**
     * Asks for the credit of the accounts that have a limit, and tells about the ones that became low.
     *
     * @internal The command payamak:credit uses it.
     *
     * @return list<ProviderCredit>
     */
    public function alertLowCredit(): array
    {
        $settings = $this->settings();
        $credits = (new AskProvider(self::app(), $settings, $this->fake))->credits(onlyLimited: true);
        (new AlertLowCredit(self::app(), $settings, $this))->handle($credits);

        return $credits;
    }

    /** @internal Whether the schedule should check the credit. The application's accounts are only read when it runs. */
    public function checksCredit(): bool
    {
        return $this->findAccounts !== null || $this->settings()->alerts();
    }

    /**
     * Asks a provider for the messages that people sent to your line. Some providers give each message only once, so
     * store what you get. The guide says which.
     *
     * @return list<ReceivedMessage>
     *
     * @throws InvalidSettings When the provider can't tell.
     * @throws RequestFailed
     */
    public function received(string $provider): array
    {
        return $this->ask()->received($provider);
    }

    /** Records messages in a test, in place of sending them. */
    public function fake(): PayamakFake
    {
        return $this->fake = new PayamakFake;
    }

    /**
     * @internal Use to().
     *
     * @param  list<string>|null  $failover
     */
    public function deliver(string $number, Message $message, ?array $failover = null, ?bool $allowDuplicates = null, ?int $id = null, ?DateTimeImmutable $at = null): Receipt
    {
        $settings = $this->settings();

        return $this->sender($settings)->handle($number, $message, $failover ?? $settings->failover, $allowDuplicates ?? $settings->allowDuplicates, $id, $at);
    }

    /**
     * @internal Use to().
     *
     * @param  list<string>  $numbers
     * @param  list<string>|null  $failover
     * @return list<SendResult>
     */
    public function deliverEach(array $numbers, Message $message, ?array $failover = null, ?bool $allowDuplicates = null, ?int $id = null, ?DateTimeImmutable $at = null): array
    {
        $settings = $this->settings();

        return $this->sender($settings)->handleEach($numbers, $message, $failover ?? $settings->failover, $allowDuplicates ?? $settings->allowDuplicates, $id, $at);
    }

    private function sender(Settings $settings): SendMessage
    {
        return new SendMessage(self::app(), $settings, $this->custom, $this->fake, $this->findTemplate);
    }

    private function ask(): AskProvider
    {
        return new AskProvider(self::app(), $this->settings(), $this->fake);
    }

    private function settings(): Settings
    {
        $accounts = $this->findAccounts === null ? null : ($this->findAccounts)();

        return new Settings((array) self::app()->make('config')->get('payamak'), array_keys($this->custom), array_values([...$accounts ?? []]));
    }

    /** The current application. This object outlives a request under Octane, which has a new one for each. */
    private static function app(): Application
    {
        $app = Container::getInstance();
        assert($app instanceof Application);

        return $app;
    }
}
