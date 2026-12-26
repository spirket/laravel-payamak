package payamak

import (
	"context"
	"fmt"
	"log/slog"
	"maps"
	"slices"
	"strings"
	"sync/atomic"

	"go.laravel.com"
	"go.laravel.com/config"
	"go.laravel.com/event"
	"go.laravel.com/routing"
)

// Receipt says who sent a message.
type Receipt struct {
	// Provider is the provider's name.
	Provider string
	// ID is the provider's number for the message, for support or for its
	// delivery reports.
	ID string
}

// MessageSent is the event of a message that a provider accepted.
type MessageSent struct {
	// To is the number, such as 09121234567.
	To      string
	Message Message
	Receipt Receipt
}

// MessageFailed is the event of a message that failed, or that no provider
// confirmed.
type MessageFailed struct {
	// To is the number, such as 09121234567.
	To      string
	Message Message
	// Err is a [*FailedError] or an [*UnconfirmedError].
	Err error
}

// Service sends an application's messages. Use it through [To].
type Service struct {
	cfg  Config
	fake atomic.Pointer[FakeFunc]
}

// FakeFunc answers for every provider in a test. It gets the provider's name,
// and it returns what [Provider.Send] returns.
type FakeFunc func(provider string, message Message, delivery Delivery) (id string, err error)

// Fake passes each message to answer in place of sending it. Tests use it
// through the payamaktest package.
func (s *Service) Fake(answer FakeFunc) { s.fake.Store(&answer) }

// Package installs the service and the notification channel in a Laravel
// application. List [New] in laravel.Options.Packages.
type Package struct {
	configure []func(cfg *Config)
}

// New returns the package. Each configure function changes the settings that
// the package read from the environment.
func New(configure ...func(cfg *Config)) *Package {
	return &Package{configure: configure}
}

// Register implements [laravel.Package].
func (p *Package) Register(app *laravel.Registrar) error {
	cfg := fromEnv(app.Env())
	for _, change := range p.configure {
		change(&cfg)
	}
	if err := cfg.check(); err != nil {
		return err
	}
	app.Services(&Service{cfg: cfg})
	app.NotificationChannels(Channel)
	app.Migrations(migration)
	if cfg.Inbox && cfg.Store {
		app.Web(func(route *routing.Router, _ *config.Config) {
			route.Get("/payamak", inbox)
		})
	}

	return nil
}

// Pending is a message that has a number and no content yet.
type Pending struct {
	to              string
	provider        string
	failover        []string
	setFailover     bool
	allowDuplicates *bool
}

// To starts a message to an Iranian mobile number. It can have Persian digits,
// spaces, and +98.
func To(number string) *Pending { return &Pending{to: number} }

// Via sends the message through this provider first. The failover providers
// still follow.
func (p Pending) Via(provider string) *Pending {
	p.provider = provider

	return &p
}

// Failover sets the providers to try after the first one, for this message.
// Without any, failover is off.
func (p Pending) Failover(providers ...string) *Pending {
	p.failover, p.setFailover = providers, true

	return &p
}

// AllowDuplicates changes [Config.AllowDuplicates] for this message.
func (p Pending) AllowDuplicates(allow bool) *Pending {
	p.allowDuplicates = &allow

	return &p
}

// Send sends text and returns once a provider accepts it. The error is an
// [*InvalidError], a [*FailedError], or an [*UnconfirmedError].
func (p *Pending) Send(ctx context.Context, text string) (Receipt, error) {
	return p.deliver(ctx, Message{Text: text})
}

// Template sends the template that [Config.Templates] has under this name.
// A name that isn't there goes to the first provider as it is, as the
// template's own name or number.
func (p *Pending) Template(ctx context.Context, name string, vars Vars) (Receipt, error) {
	return p.deliver(ctx, Message{Template: name, Vars: vars})
}

// step is one provider's turn, ready to send.
type step struct {
	provider provider
	delivery Delivery
}

func (p *Pending) deliver(ctx context.Context, message Message) (Receipt, error) {
	service := laravel.ServicesOf[*Service](ctx)
	if message.ID == 0 {
		message.ID = newID()
	}
	to, err := normalize(p.to)
	if err != nil {
		return Receipt{}, err
	}
	if err := message.Validate(); err != nil {
		return Receipt{}, err
	}
	steps, err := service.plan(p, to, message)
	if err != nil {
		return Receipt{}, err
	}

	allowDuplicates := service.cfg.AllowDuplicates
	if p.allowDuplicates != nil {
		allowDuplicates = *p.allowDuplicates
	}

	answer := service.fake.Load()
	if answer != nil {
		for i := range steps {
			name := steps[i].provider.name
			steps[i].provider = provider{name: name, custom: ProviderFunc(func(_ context.Context, d Delivery) (string, error) {
				return (*answer)(name, message, d)
			})}
		}
	}

	receipt, err := service.run(ctx, steps, allowDuplicates)
	if answer == nil {
		service.record(ctx, to, message, receipt, err)
	}

	return receipt, err
}

// record stores the message and dispatches its event. The message is out by
// now, so a mistake here is only reported: an error would make the queue send
// the message again.
func (s *Service) record(ctx context.Context, to string, message Message, receipt Receipt, err error) {
	ctx = context.WithoutCancel(ctx)
	if s.cfg.Store {
		if err := store(ctx, to, message, receipt, err); err != nil {
			laravel.Report(ctx, fmt.Errorf("payamak: a message couldn't be stored in %s. Run the migrations, or set PAYAMAK_STORE=false: %w", table, err))
		}
	}

	var happened any = MessageSent{To: to, Message: message, Receipt: receipt}
	if err != nil {
		happened = MessageFailed{To: to, Message: message, Err: err}
	}
	if err := event.Dispatch(ctx, happened); err != nil {
		laravel.Report(ctx, fmt.Errorf("payamak: a listener failed: %w", err))
	}
}

// plan lists the message's providers, each with its version of the message. It
// finds mistakes before any provider is asked, so a wrong template doesn't wait
// for the day that failover is needed.
func (s *Service) plan(p *Pending, to string, message Message) ([]step, error) {
	first, failover := s.cfg.Provider, s.cfg.Failover
	if message.Provider != "" {
		first = message.Provider
	}
	if p.provider != "" {
		first = p.provider
	}
	if p.setFailover {
		failover = p.failover
	}
	if first == Fake {
		failover = nil
	}

	versions, configured := s.cfg.Templates[message.Template]
	var steps []step
	var seen []string
	for i, name := range append([]string{first}, failover...) {
		if slices.Contains(seen, name) {
			continue
		}
		seen = append(seen, name)
		if err := s.cfg.checkProvider(name); err != nil {
			return nil, &InvalidError{Reason: strings.TrimPrefix(err.Error(), "payamak: ")}
		}
		if i > 0 && name == Fake {
			return nil, &InvalidError{Reason: "failover can't use fake, because it sends nothing"}
		}

		p, _ := s.cfg.provider(name)
		d := Delivery{ID: message.ID, To: to, Text: message.Text}
		if message.Template != "" && name == Fake {
			d.Template = message.Template
			for _, name := range slices.Sorted(maps.Keys(message.Vars)) {
				d.Params = append(d.Params, Param{Name: name, Value: message.Vars[name]})
			}
		} else if message.Template != "" {
			version, ok := versions[name]
			if !ok && (configured || i > 0) {
				continue
			}
			if !ok {
				version = Template{ID: message.Template}
				if err := s.cfg.checkTemplate(message.Template, name, version); err != nil {
					return nil, &InvalidError{Reason: strings.TrimPrefix(err.Error(), "payamak: ")}
				}
			}
			var err error
			if d, err = version.fill(d, message.Template, p, message.Vars); err != nil {
				return nil, err
			}
		}
		steps = append(steps, step{provider: p, delivery: d})
	}
	if len(steps) == 0 {
		return nil, &InvalidError{Reason: fmt.Sprintf("the template %q has no version for %s", message.Template, strings.Join(seen, " or "))}
	}

	return steps, nil
}

// run tries the providers in order until one accepts the message.
func (s *Service) run(ctx context.Context, steps []step, allowDuplicates bool) (Receipt, error) {
	var attempts []Attempt
	unconfirmed := false
	for i, step := range steps {
		if err := ctx.Err(); err != nil && !unconfirmed {
			return Receipt{}, err
		}
		name := step.provider.name
		result := s.try(ctx, step)
		if result.outcome == accepted {
			return Receipt{Provider: name, ID: result.id}, nil
		}

		attempts = append(attempts, Attempt{Provider: name, Reason: result.reason})
		unconfirmed = unconfirmed || result.outcome == unknown
		goOn := result.outcome == rejected || result.outcome == unknown && allowDuplicates
		if !goOn {
			return Receipt{}, failure(attempts, unconfirmed, result.outcome == refused)
		}
		if i < len(steps)-1 {
			slog.WarnContext(ctx, "A provider didn't send a text message, so the next one gets it.",
				"provider", name, "reason", result.reason, "next", steps[i+1].provider.name)
		}
	}

	return Receipt{}, failure(attempts, unconfirmed, false)
}

func failure(attempts []Attempt, unconfirmed, recipient bool) error {
	if unconfirmed {
		return &UnconfirmedError{Attempts: attempts}
	}

	return &FailedError{Attempts: attempts, Recipient: recipient}
}

// try sends a message through one provider. When the answer is missing, it asks
// the provider what became of the message, if the provider can tell.
func (s *Service) try(ctx context.Context, step step) result {
	p, d := step.provider, step.delivery
	if p.custom != nil {
		return custom(p.custom.Send(ctx, d))
	}

	api := p.api(&s.cfg)
	send, needsSender := p.text, p.needsSender
	if d.Template != "" {
		send, needsSender = p.template, p.templatesNeedSender
	}
	if needsSender && api.Sender == "" {
		return reject(strings.ToUpper(p.name) + "_SENDER isn't set")
	}
	result := send(ctx, api, d)
	if result.outcome != unknown || p.confirm == nil {
		return result
	}

	confirmed := p.confirm(ctx, api, d)
	if confirmed.outcome == unknown {
		return result
	}

	return confirmed
}
