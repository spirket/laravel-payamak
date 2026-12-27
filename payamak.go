package payamak

import (
	"context"
	"fmt"
	"sync/atomic"
	"time"

	"go.laravel.com"
	"go.laravel.com/schedule"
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
	// Attempts has the providers that failed before this one, in order. It is empty
	// when the first one sent the message.
	Attempts []Attempt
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
	cfg    Config
	fake   atomic.Pointer[FakeFunc]
	reader atomic.Pointer[FakeReader]
}

// operation is the service in one message or question, with the accounts of that
// moment. Its cfg takes the place of the service's.
type operation struct {
	*Service
	cfg Config
}

// begin asks the application for its accounts. Nothing keeps them after the
// operation.
func begin(ctx context.Context) (operation, error) {
	op := operation{Service: laravel.ServicesOf[*Service](ctx)}
	op.cfg = op.Service.cfg
	if op.cfg.FindAccounts == nil {
		return op, nil
	}
	accounts, err := op.cfg.FindAccounts(ctx)
	if err != nil {
		return op, fmt.Errorf("payamak: the accounts couldn't be read: %w", err)
	}
	if len(accounts) > 0 {
		op.cfg, err = op.cfg.withAccounts(accounts)
	}

	return op, err
}

// FakeFunc answers for every provider in a test. It gets the provider's name,
// and it returns what [Provider.Send] returns.
type FakeFunc func(provider string, message Message, delivery Delivery) (id string, err error)

// Fake passes each message to answer in place of sending it. Tests use it
// through the payamaktest package.
func (s *Service) Fake(answer FakeFunc) { s.fake.Store(&answer) }

// FakeReads passes each question of [Status], [Credit], and [Received] to
// reader. Tests use it through the payamaktest package.
func (s *Service) FakeReads(reader FakeReader) { s.reader.Store(&reader) }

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
	app.Commands(&creditCommand{}, &publishCommand{base: app.Config().App.BasePath})
	if cfg.alerts() {
		app.Schedule(func(_ context.Context, s *schedule.Schedule) {
			s.Command("payamak:credit --alert").Hourly().WithoutOverlapping()
		})
	}

	return nil
}

// Pending is a message that has a number and no content yet.
type Pending struct {
	to              []string
	provider        string
	failover        []string
	setFailover     bool
	allowDuplicates *bool
	at              time.Time
}

// To starts a message to an Iranian mobile number. It can have Persian digits,
// spaces, and +98. With more than one number, use [Pending.SendEach].
func To(numbers ...string) *Pending { return &Pending{to: numbers} }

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

// At makes the provider keep the message until this time. Only text can wait, and
// providers that can't keep it are skipped. It returns once a provider accepts
// the message, and this package can't take it back.
func (p Pending) At(at time.Time) *Pending {
	p.at = at

	return &p
}

// Send sends text and returns once a provider accepts it. The error is an
// [*InvalidError], a [*FailedError], or an [*UnconfirmedError].
func (p *Pending) Send(ctx context.Context, text string) (Receipt, error) {
	return p.deliver(ctx, Message{Text: text})
}

// SendResult is what became of a text for one of its numbers.
type SendResult struct {
	// To is the number, such as 09121234567.
	To string
	// Receipt is empty when Err isn't nil.
	Receipt Receipt
	// Err is a [*FailedError] or an [*UnconfirmedError]. It is the context's error
	// when that ended before the number's turn.
	Err error
}

// SendEach sends one text to all the numbers, and returns a result for each in
// their order. A number that is there twice gets one message. Providers that take
// many numbers get them in one request, and the others get one request for each
// number, so send a long list from a queued job. With failover on, the next
// provider gets only the numbers that a provider didn't send to.
//
// The error is an [*InvalidError], such as for a wrong number, and then nothing
// was sent.
func (p *Pending) SendEach(ctx context.Context, text string) ([]SendResult, error) {
	return p.deliverEach(ctx, Message{Text: text})
}

// Template sends the template that [Config.Templates] has under this name.
// A name that isn't there goes to the first provider as it is, as the
// template's own name or number.
func (p *Pending) Template(ctx context.Context, name string, vars Vars) (Receipt, error) {
	return p.deliver(ctx, Message{Template: name, Vars: vars})
}

// Call calls the number and reads text to the person who answers. Providers
// that can't make the call are skipped: some have no voice calls, and some read
// only a code, such as "1234". It returns once a provider accepts the call, not
// once someone answers it.
func (p *Pending) Call(ctx context.Context, text string) (Receipt, error) {
	return p.deliver(ctx, Message{Text: text, Voice: true})
}

// CallTemplate calls the number and reads a template of [Pending.Template].
func (p *Pending) CallTemplate(ctx context.Context, name string, vars Vars) (Receipt, error) {
	return p.deliver(ctx, Message{Template: name, Vars: vars, Voice: true})
}
