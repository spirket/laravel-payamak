<?php

namespace Negahi\Payamak;

use Negahi\Payamak\Exceptions\InvalidMessage;
use Negahi\Payamak\Exceptions\InvalidSettings;
use Negahi\Payamak\Providers\Amoot;
use Negahi\Payamak\Providers\Asanak;
use Negahi\Payamak\Providers\Farapayamak;
use Negahi\Payamak\Providers\FarazSms;
use Negahi\Payamak\Providers\Ghasedak;
use Negahi\Payamak\Providers\HttpProvider;
use Negahi\Payamak\Providers\IpPanel;
use Negahi\Payamak\Providers\Kavenegar;
use Negahi\Payamak\Providers\Magfa;
use Negahi\Payamak\Providers\Mediana;
use Negahi\Payamak\Providers\Melipayamak;
use Negahi\Payamak\Providers\MsgWay;
use Negahi\Payamak\Providers\Najva;
use Negahi\Payamak\Providers\NikSms;
use Negahi\Payamak\Providers\PayamResan;
use Negahi\Payamak\Providers\RayganSms;
use Negahi\Payamak\Providers\SmsIr;

/**
 * The checked settings in config/payamak.php.
 *
 * @internal
 */
final class Settings
{
    public const FAKE = 'fake';

    /** @var array<string, class-string<HttpProvider>> */
    public const PROVIDERS = [
        Kavenegar::NAME => Kavenegar::class,
        SmsIr::NAME => SmsIr::class,
        Melipayamak::NAME => Melipayamak::class,
        Farapayamak::NAME => Farapayamak::class,
        FarazSms::NAME => FarazSms::class,
        PayamResan::NAME => PayamResan::class,
        NikSms::NAME => NikSms::class,
        Ghasedak::NAME => Ghasedak::class,
        Magfa::NAME => Magfa::class,
        IpPanel::NAME => IpPanel::class,
        Asanak::NAME => Asanak::class,
        Amoot::NAME => Amoot::class,
        MsgWay::NAME => MsgWay::class,
        Najva::NAME => Najva::class,
        Mediana::NAME => Mediana::class,
        RayganSms::NAME => RayganSms::class,
    ];

    public readonly string $provider;

    /** @var list<string> */
    public readonly array $failover;

    public readonly bool $allowDuplicates;

    public readonly float $timeout;

    public readonly string $fakeResult;

    public readonly bool $store;

    public readonly bool $lowCreditLog;

    /** @var list<string> */
    public readonly array $lowCreditNumbers;

    /** @var array<string, array<string, array{id?: string|int, params?: list<string>, text?: string}>> */
    public readonly array $templates;

    /** @var array<string, array<string, mixed>> */
    private readonly array $accounts;

    /** Whether the accounts are the application's own, and not those of config/payamak.php. */
    private readonly bool $ownAccounts;

    /**
     * @param  array<string, mixed>  $config
     * @param  list<string>  $custom  The names of the application's own providers.
     * @param  list<array<string, mixed>>  $accounts  What the application's accountsUsing() found. The config's are used when it is empty.
     */
    public function __construct(array $config, private readonly array $custom, array $accounts = [])
    {
        $this->ownAccounts = $accounts !== [];
        if ($this->ownAccounts) {
            $config['accounts'] = self::byProvider($accounts);
            $names = array_keys(array_filter($config['accounts'], static fn (array $account): bool => empty($account['disabled'])));
            $config['provider'] = $names[0] ?? '';
            $config['failover'] = array_slice($names, 1);
        }
        $this->provider = (string) ($config['provider'] ?? '') ?: ($this->ownAccounts ? '' : self::FAKE);
        $this->failover = self::names($config['failover'] ?? '');
        $this->allowDuplicates = (bool) ($config['allow_duplicates'] ?? false);
        $this->timeout = (float) ($config['timeout'] ?? 10);
        $this->fakeResult = (string) ($config['fake_result'] ?? 'sent');
        $this->store = (bool) ($config['store'] ?? false);
        $this->lowCreditLog = (bool) ($config['low_credit_log'] ?? true);
        $this->lowCreditNumbers = self::names($config['low_credit_numbers'] ?? '');
        $this->templates = $config['templates'] ?? [];
        $this->accounts = $config['accounts'] ?? [];
        $this->check();
    }

    /** @return array{username: string, key: string, sender: string, url: string} The url is empty unless it is set. */
    public function account(string $name): array
    {
        $account = $this->accounts[$name] ?? [];

        return [
            'username' => (string) ($account['username'] ?? ''),
            'key' => (string) ($account['key'] ?? ''),
            'sender' => (string) ($account['sender'] ?? ''),
            'url' => rtrim((string) ($account['url'] ?? ''), '/'),
        ];
    }

    /** The credit that is low enough for an alert. It is 0 when there is none. */
    public function lowCredit(string $name): int
    {
        return (int) ($this->accounts[$name]['low_credit'] ?? 0);
    }

    /** Whether the application turned the account off. */
    public function isDisabled(string $name): bool
    {
        return ! empty($this->accounts[$name]['disabled']);
    }

    /** Whether an account has a limit for its credit. */
    public function alerts(): bool
    {
        return array_filter(array_keys($this->accounts), fn (string $name): bool => $this->lowCredit($name) > 0 && ! $this->isDisabled($name)) !== [];
    }

    public function isCustom(string $name): bool
    {
        return in_array($name, $this->custom, true);
    }

    /** Whether the provider gets a template's values by their order. */
    public function isPositional(string $name): bool
    {
        return isset(self::PROVIDERS[$name]) && (self::PROVIDERS[$name])::POSITIONAL;
    }

    public function checkProvider(string $name): void
    {
        if ($name === self::FAKE || $this->isCustom($name)) {
            return;
        }
        $class = self::PROVIDERS[$name] ?? null;
        if ($class === null) {
            $names = [self::FAKE, ...array_keys(self::PROVIDERS), ...$this->custom];
            sort($names);
            throw new InvalidSettings("There is no text message provider \"$name\". The providers are ".implode(', ', $names).'.');
        }

        $account = $this->account($name);
        $prefix = strtoupper($name);
        if ($account['key'] === '') {
            throw new InvalidSettings($this->ownAccounts ? "The application's account for $name needs a key." : "$name needs {$prefix}_".$class::KEY.'.');
        }
        if ($class::USERNAME && $account['username'] === '') {
            throw new InvalidSettings($this->ownAccounts ? "The application's account for $name needs a username." : "$name needs {$prefix}_USERNAME.");
        }
        if ($class::NUMERIC_SENDER && $account['sender'] !== '' && ! self::isNumber($account['sender'])) {
            throw new InvalidSettings(($this->ownAccounts ? "The sender of $name" : "{$prefix}_SENDER")." is \"{$account['sender']}\", but it can only have digits.");
        }
    }

    /** @param array{id?: string|int, params?: list<string>, text?: string} $version */
    public function checkTemplate(string $name, string $provider, array $version): void
    {
        $id = (string) ($version['id'] ?? '');
        $class = self::PROVIDERS[$provider] ?? null;
        if ($class === null && $provider !== self::FAKE && ! $this->isCustom($provider)) {
            throw new InvalidSettings("The template \"$name\" is for \"$provider\", which isn't a provider.");
        }
        if (($id === '') === (($version['text'] ?? '') === '')) {
            throw new InvalidSettings("The template \"$name\" needs either an id or a text for $provider.");
        }
        if ($id !== '' && $class !== null && ! $class::TEMPLATES) {
            throw new InvalidSettings("$provider has no templates, so give the template \"$name\" a text for it.");
        }
        if ($id === '' && $class !== null && ! $class::TEXTS) {
            throw new InvalidSettings("$provider sends only templates, so give the template \"$name\" an id for it.");
        }
        if ($id !== '' && $class !== null && $class::NUMERIC_TEMPLATES && ! self::isNumber($id)) {
            throw new InvalidSettings("The template \"$name\" has the id \"$id\" for $provider, but it must be a number.");
        }
    }

    private function check(): void
    {
        if ($this->timeout <= 0) {
            throw new InvalidSettings("The timeout is $this->timeout, but PAYAMAK_TIMEOUT must be 1 or more.");
        }
        if (! in_array($this->fakeResult, ['sent', 'failed', 'unconfirmed'], true)) {
            throw new InvalidSettings("PAYAMAK_FAKE_RESULT is \"$this->fakeResult\", but it can only be sent, failed, or unconfirmed.");
        }
        if ($this->provider !== '') {
            $this->checkProvider($this->provider);
        }
        foreach ($this->failover as $name) {
            if ($name === self::FAKE) {
                throw new InvalidSettings("Failover can't use fake, because it sends nothing.");
            }
            $this->checkProvider($name);
        }
        foreach (array_keys(self::PROVIDERS) as $name) {
            $limit = $this->accounts[$name]['low_credit'] ?? null;
            if ($limit === null || $limit === '' || $this->isDisabled($name) || ($this->ownAccounts && (string) $limit === '0')) {
                continue;
            }
            $variable = $this->ownAccounts ? "The low_credit of $name" : strtoupper($name).'_LOW_CREDIT';
            if (! self::isNumber((string) $limit) || (int) $limit === 0) {
                throw new InvalidSettings("$variable must be a whole number above 0.");
            }
            $this->checkProvider($name);
        }
        foreach ($this->lowCreditNumbers as $number) {
            try {
                Number::normalize($number);
            } catch (InvalidMessage) {
                throw new InvalidSettings("PAYAMAK_LOW_CREDIT_NUMBERS has something that isn't an Iranian mobile number.");
            }
        }
        foreach ($this->templates as $name => $versions) {
            foreach ($versions as $provider => $version) {
                $this->checkTemplate((string) $name, (string) $provider, $version);
            }
        }
    }

    /**
     * @param  list<array<string, mixed>>  $accounts
     * @return array<string, array<string, mixed>>
     */
    private static function byProvider(array $accounts): array
    {
        $named = [];
        foreach ($accounts as $account) {
            $name = (string) ($account['provider'] ?? '');
            if ($name === '' || isset($named[$name])) {
                throw new InvalidSettings($name === '' ? "One of the application's accounts has no provider." : "The application gave more than one account for $name.");
            }
            $named[$name] = $account;
        }

        return $named;
    }

    public static function isNumber(string $text): bool
    {
        return ctype_digit($text) && strlen($text) <= 18;
    }

    /** @return list<string> */
    private static function names(mixed $names): array
    {
        $names = is_array($names) ? $names : explode(',', (string) $names);

        return array_values(array_filter(array_map(static fn ($name): string => trim((string) $name), $names), static fn (string $name): bool => $name !== ''));
    }
}
