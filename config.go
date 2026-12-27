package payamak

import (
	"context"
	"fmt"
	"maps"
	"slices"
	"strings"
	"time"

	"go.laravel.com/config"
)

// The providers' names, for PAYAMAK_PROVIDER, PAYAMAK_FAILOVER, [Pending.Via],
// and the keys of [Config.Templates].
const (
	Kavenegar   = "kavenegar"
	SMSIR       = "smsir"
	Melipayamak = "melipayamak"
	Farapayamak = "farapayamak"
	FarazSMS    = "farazsms"
	PayamResan  = "payamresan"
	NikSMS      = "niksms"
	Ghasedak    = "ghasedak"
	Magfa       = "magfa"
	IPPanel     = "ippanel"
	Asanak      = "asanak"
	Amoot       = "amoot"
	MsgWay      = "msgway"
	Najva       = "najva"
	Mediana     = "mediana"
	RayganSMS   = "raygansms"
	// Fake sends nothing. It writes messages to the application's log, and to the
	// payamak_messages table when [Config.Store] is on.
	Fake = "fake"
)

// Config has the package's settings. [New] reads them from the environment.
type Config struct {
	// Provider sends the messages. It is Fake unless PAYAMAK_PROVIDER is set.
	Provider string
	// Failover has the providers to try, in order, when Provider refuses a
	// message or can't be reached. Failover is off when it is empty.
	Failover []string
	// AllowDuplicates goes on to the next provider even when the message may
	// have been sent already, so someone can get it twice. It suits login
	// codes, where a second message is better than none.
	AllowDuplicates bool
	// Timeout is how long one request to a provider can take. It is 10 seconds
	// unless PAYAMAK_TIMEOUT is set.
	Timeout time.Duration
	// Templates has the templates that you made in the providers' panels, by a
	// name that you choose and then by provider:
	//
	//	cfg.Templates = map[string]map[string]payamak.Template{
	//		"login": {
	//			payamak.Kavenegar: {ID: "login-code"},
	//			payamak.SMSIR:     {ID: "123456", Params: []string{"CODE=code"}},
	//			payamak.NikSMS:    {Text: "کد ورود: {code}"},
	//		},
	//	}
	Templates map[string]map[string]Template
	// FindTemplate finds a template by your name for it, such as in a table that
	// an admin can change. It returns the versions by provider, as in Templates.
	// It is asked for each message with a template, so cache its answer. When it
	// finds none, the template comes from Templates.
	FindTemplate func(ctx context.Context, name string) (map[string]Template, error)

	// Providers has your own providers, by name. Failover, templates, and tests
	// treat them like the included ones.
	Providers map[string]Provider

	// FakeResult is what Fake answers: sent, failed, or unconfirmed. It is sent
	// unless PAYAMAK_FAKE_RESULT is set.
	FakeResult string
	// Store keeps every message and its result in the payamak_messages table, for
	// [Inbox]. It is off unless PAYAMAK_STORE is set. The command
	// "payamak:publish migrations" gives your application the table's migrations.
	// The messages can have login codes.
	Store bool

	// LowCreditLog writes a warning to the log when an account's credit reaches its
	// [Account.LowCredit]. It is on unless PAYAMAK_LOW_CREDIT_LOG is false.
	LowCreditLog bool
	// LowCreditNumbers get a text message about it too. They come from
	// PAYAMAK_LOW_CREDIT_NUMBERS. For another kind of notification, listen to
	// [CreditLow].
	LowCreditNumbers []string

	// Accounts has your account at each provider, by the provider's name. [New]
	// reads them from variables such as KAVENEGAR_API_KEY and KAVENEGAR_SENDER.
	Accounts map[string]*Account
	// FindAccounts finds your accounts, such as in a table that an admin can change.
	// The first one that is on sends the messages, and the others are its failover,
	// in order. They take the place of Provider, Failover, and Accounts, which are
	// used when it finds none. It is asked once for each message or question, and
	// its answer isn't kept, so a change works at once in every process.
	FindAccounts func(ctx context.Context) ([]Account, error)

	// found says that the accounts are from FindAccounts.
	found bool
}

// Account is an account at a provider.
type Account struct {
	// Provider is the provider's name. Only [Config.FindAccounts] needs it.
	Provider string
	// Disabled turns the account off. Messages skip it, also when the code names
	// its provider, and [Status] still works for what it sent.
	Disabled bool
	// Username is for the providers that also need one, such as Melipayamak. For
	// Magfa it is the username and the domain, such as "user/domain".
	Username string
	// Key is the API key, or the password for the providers without one.
	Key string
	// Sender is the line that messages go out from. The guide says which
	// providers need it, and which use a line of their own without it.
	Sender string
	// LowCredit is the credit that is low enough for an alert, in the unit of
	// [Balance]. Alerts are off when it is zero.
	LowCredit int
	// URL replaces the address of the provider's API, such as with its sandbox.
	URL string
}

// Template is one provider's version of a template.
type Template struct {
	// ID is the template's name, number, or code in the provider's panel.
	ID string
	// Params lists the values that the provider gets, each as the name of a
	// variable, such as "code", or as "CODE=code" when the provider calls it
	// something else. The guide says which providers go by the order. Without
	// Params, every variable goes under its own name.
	Params []string
	// Text sends the template as normal text instead of ID, with each variable
	// in braces, such as "کد ورود: {code}".
	Text string
}

func fromEnv(env *config.Env) Config {
	provider := env.String("PAYAMAK_PROVIDER", Fake)

	accounts := map[string]*Account{}
	for name, p := range providers {
		prefix := strings.ToUpper(name)
		account := &Account{Key: env.String(prefix+"_"+p.key, ""), Sender: env.String(prefix+"_SENDER", ""), LowCredit: env.Int(prefix+"_LOW_CREDIT", 0)}
		if p.username {
			account.Username = env.String(prefix+"_USERNAME", "")
		}
		accounts[name] = account
	}

	return Config{
		Provider:         provider,
		Failover:         env.List("PAYAMAK_FAILOVER"),
		AllowDuplicates:  env.Bool("PAYAMAK_ALLOW_DUPLICATES", false),
		FakeResult:       env.String("PAYAMAK_FAKE_RESULT", "sent"),
		Store:            env.Bool("PAYAMAK_STORE", false),
		Timeout:          time.Duration(env.Int("PAYAMAK_TIMEOUT", 10)) * time.Second,
		LowCreditLog:     env.Bool("PAYAMAK_LOW_CREDIT_LOG", true),
		LowCreditNumbers: env.List("PAYAMAK_LOW_CREDIT_NUMBERS"),
		Accounts:         accounts,
	}
}

// account returns an empty account when there is none.
func (cfg Config) account(name string) Account {
	if account := cfg.Accounts[name]; account != nil {
		return *account
	}

	return Account{}
}

// withAccounts returns the settings with the application's own accounts.
func (cfg Config) withAccounts(accounts []Account) (Config, error) {
	cfg.Provider, cfg.Failover, cfg.Accounts, cfg.found = "", nil, make(map[string]*Account, len(accounts)), true
	for _, account := range accounts {
		name := account.Provider
		switch {
		case name == "":
			return cfg, &InvalidError{Reason: "one of the application's accounts has no provider"}
		case cfg.Accounts[name] != nil:
			return cfg, &InvalidError{Reason: "the application gave more than one account for " + name}
		}
		cfg.Accounts[name] = &account
		switch {
		case account.Disabled:
		case cfg.Provider == "":
			cfg.Provider = name
		default:
			cfg.Failover = append(cfg.Failover, name)
		}
	}
	if err := cfg.checkAccounts(); err != nil {
		return cfg, invalid(err)
	}

	return cfg, nil
}

// alerts says whether the credit needs checks. The application's accounts are
// only read when the check runs.
func (cfg Config) alerts() bool {
	if cfg.FindAccounts != nil {
		return true
	}
	for _, account := range cfg.Accounts {
		if account != nil && account.LowCredit > 0 && !account.Disabled {
			return true
		}
	}

	return false
}

// check finds settings that would stop messages later.
func (cfg Config) check() error {
	if cfg.Timeout <= 0 {
		return fmt.Errorf("payamak: the timeout is %s, but PAYAMAK_TIMEOUT must be 1 or more", cfg.Timeout)
	}
	if !slices.Contains([]string{"sent", "failed", "unconfirmed"}, cfg.FakeResult) {
		return fmt.Errorf("payamak: PAYAMAK_FAKE_RESULT is %q, but it can only be sent, failed, or unconfirmed", cfg.FakeResult)
	}
	for name := range cfg.Providers {
		if _, ok := providers[name]; ok || name == Fake || name == "" {
			return fmt.Errorf("payamak: your own provider can't have the name %q", name)
		}
	}
	if err := cfg.checkAccounts(); err != nil {
		return err
	}
	for _, number := range cfg.LowCreditNumbers {
		if _, err := normalize(number); err != nil {
			return fmt.Errorf("payamak: PAYAMAK_LOW_CREDIT_NUMBERS has something that isn't an Iranian mobile number")
		}
	}
	for name, versions := range cfg.Templates {
		for provider, template := range versions {
			if err := cfg.checkTemplate(name, provider, template); err != nil {
				return err
			}
		}
	}

	return nil
}

// checkAccounts checks the accounts that messages go through.
func (cfg Config) checkAccounts() error {
	if cfg.Provider != "" || !cfg.found {
		if err := cfg.checkProvider(cfg.Provider); err != nil {
			return err
		}
	}
	for _, name := range cfg.Failover {
		if name == Fake {
			return fmt.Errorf("payamak: failover can't use fake, because it sends nothing")
		}
		if err := cfg.checkProvider(name); err != nil {
			return err
		}
	}
	for name := range providers {
		account := cfg.account(name)
		switch {
		case account.LowCredit == 0 || account.Disabled:
			continue
		case account.LowCredit < 0 && cfg.found:
			return fmt.Errorf("payamak: the LowCredit of %s must be above 0", name)
		case account.LowCredit < 0:
			return fmt.Errorf("payamak: %s_LOW_CREDIT must be above 0", strings.ToUpper(name))
		}
		if err := cfg.checkProvider(name); err != nil {
			return err
		}
	}

	return nil
}

// provider finds an included provider or one of [Config.Providers].
func (cfg Config) provider(name string) (provider, bool) {
	if custom, ok := cfg.Providers[name]; ok {
		return provider{name: name, custom: custom}, true
	}
	if name == Fake {
		return provider{name: Fake, custom: fake(cfg.FakeResult)}, true
	}
	p, ok := providers[name]

	return p, ok
}

func (cfg Config) checkProvider(name string) error {
	p, ok := cfg.provider(name)
	if !ok {
		return fmt.Errorf("payamak: there is no provider %q. The providers are %s", name, strings.Join(cfg.providerNames(), ", "))
	}
	if p.custom != nil {
		return nil
	}

	account := cfg.account(name)
	prefix := strings.ToUpper(name)
	switch {
	case account.Key == "" && cfg.found:
		return fmt.Errorf("payamak: the application's account for %s needs a key", name)
	case account.Key == "":
		return fmt.Errorf("payamak: %s needs %s_%s", name, prefix, p.key)
	case p.username && account.Username == "" && cfg.found:
		return fmt.Errorf("payamak: the application's account for %s needs a username", name)
	case p.username && account.Username == "":
		return fmt.Errorf("payamak: %s needs %s_USERNAME", name, prefix)
	case p.numericSender && account.Sender != "" && !isNumber(account.Sender) && cfg.found:
		return fmt.Errorf("payamak: the sender of %s is %q, but it can only have digits", name, account.Sender)
	case p.numericSender && account.Sender != "" && !isNumber(account.Sender):
		return fmt.Errorf("payamak: %s_SENDER is %q, but it can only have digits", prefix, account.Sender)
	}

	return nil
}

func (cfg Config) checkTemplate(name, provider string, template Template) error {
	p, ok := cfg.provider(provider)
	switch {
	case !ok:
		return fmt.Errorf("payamak: the template %q is for %q, which isn't a provider", name, provider)
	case (template.ID == "") == (template.Text == ""):
		return fmt.Errorf("payamak: the template %q needs either an ID or a text for %s", name, provider)
	case template.ID != "" && p.template == nil && p.custom == nil:
		return fmt.Errorf("payamak: %s has no templates, so give the template %q a text for it", provider, name)
	case template.Text != "" && p.text == nil && p.custom == nil:
		return fmt.Errorf("payamak: %s sends only templates, so give the template %q an ID for it", provider, name)
	case template.ID != "" && p.numericTemplate && !isNumber(template.ID):
		return fmt.Errorf("payamak: the template %q has the ID %q for %s, but it must be a number", name, template.ID, provider)
	}

	return nil
}

func (cfg Config) providerNames() []string {
	names := slices.Concat([]string{Fake}, slices.Collect(maps.Keys(providers)), slices.Collect(maps.Keys(cfg.Providers)))
	slices.Sort(names)

	return names
}

func isNumber(text string) bool {
	return text != "" && len(text) <= 18 && strings.Trim(text, "0123456789") == ""
}
