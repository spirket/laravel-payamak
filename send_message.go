package payamak

import (
	"context"
	"fmt"
	"log/slog"
	"maps"
	"slices"
	"strings"
	"time"

	"go.laravel.com"
)

// step is one provider's turn, ready to send.
type step struct {
	provider provider
	delivery Delivery
}

// deliver is the action behind [Pending.Send], [Pending.Template], and the
// notification channel.
func (p *Pending) deliver(ctx context.Context, message Message) (Receipt, error) {
	service := laravel.ServicesOf[*Service](ctx)
	if message.ID == 0 {
		message.ID = newID()
	}
	if len(p.to) != 1 {
		return Receipt{}, &InvalidError{Reason: "a message goes to one number, and only SendEach sends a text to more"}
	}
	to, err := normalize(p.to[0])
	if err != nil {
		return Receipt{}, err
	}
	steps, err := service.steps(ctx, p, to, message)
	if err != nil {
		return Receipt{}, err
	}

	receipt, err := service.run(ctx, steps, service.allowsDuplicates(p))
	if service.fake.Load() == nil {
		service.record(ctx, to, message, receipt, err)
	}

	return receipt, err
}

func (s *Service) allowsDuplicates(pending *Pending) bool {
	if pending.allowDuplicates != nil {
		return *pending.allowDuplicates
	}

	return s.cfg.AllowDuplicates
}

// steps checks a message and plans it. In a test, the fake answers for every
// provider.
func (s *Service) steps(ctx context.Context, pending *Pending, to string, message Message) ([]step, error) {
	if err := message.Validate(); err != nil {
		return nil, err
	}
	if !pending.at.IsZero() {
		switch {
		case message.Voice:
			return nil, &InvalidError{Reason: "a call can't wait for a time"}
		case !pending.at.After(time.Now()):
			return nil, &InvalidError{Reason: "the time of the message is in the past"}
		}
	}
	steps, err := s.plan(ctx, pending, to, message)
	if err != nil {
		return nil, err
	}

	if answer := s.fake.Load(); answer != nil {
		for i := range steps {
			name := steps[i].provider.name
			steps[i].provider = provider{name: name, custom: ProviderFunc(func(_ context.Context, d Delivery) (string, error) {
				return (*answer)(name, message, d)
			})}
		}
	}

	return steps, nil
}

// plan lists the message's providers, each with its version of the message. It
// finds mistakes before any provider is asked, so a wrong template doesn't wait
// for the day that failover is needed.
func (s *Service) plan(ctx context.Context, pending *Pending, to string, message Message) ([]step, error) {
	first, failover := s.cfg.Provider, s.cfg.Failover
	if message.Provider != "" {
		first = message.Provider
	}
	if pending.provider != "" {
		first = pending.provider
	}
	if pending.setFailover {
		failover = pending.failover
	}
	if first == Fake {
		failover = nil
	}

	var versions map[string]Template
	if message.Template != "" && first != Fake {
		var err error
		if versions, err = s.versions(ctx, message.Template); err != nil {
			return nil, err
		}
	}
	var steps []step
	var seen, cannot []string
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
		d := Delivery{ID: message.ID, To: to, Text: message.Text, Voice: message.Voice, At: pending.at}
		if message.Template != "" && name == Fake {
			d.Template = message.Template
			for _, name := range slices.Sorted(maps.Keys(message.Vars)) {
				d.Params = append(d.Params, Param{Name: name, Value: message.Vars[name]})
			}
		} else if message.Template != "" {
			version, ok := versions[name]
			if !ok && (versions != nil || i > 0) {
				continue
			}
			if !ok {
				version = Template{ID: message.Template}
			}
			if err := s.cfg.checkTemplate(message.Template, name, version); err != nil {
				return nil, &InvalidError{Reason: strings.TrimPrefix(err.Error(), "payamak: ")}
			}
			var err error
			if d, err = version.fill(d, message.Template, p, message.Vars); err != nil {
				return nil, err
			}
		}
		if d.Voice {
			if reason := p.cannotCall(d); reason != "" {
				cannot = append(cannot, reason)
				continue
			}
		} else if !d.At.IsZero() {
			if reason := p.cannotWait(d); reason != "" {
				cannot = append(cannot, reason)
				continue
			}
		}
		steps = append(steps, step{provider: p, delivery: d})
	}
	if len(steps) == 0 && len(cannot) > 0 {
		what := "make this call"
		if !message.Voice {
			what = "send this message later"
		}

		return nil, &InvalidError{Reason: "no provider can " + what + ": " + strings.Join(cannot, "; ")}
	}
	if len(steps) == 0 {
		return nil, &InvalidError{Reason: fmt.Sprintf("the template %q has no version for %s", message.Template, strings.Join(seen, " or "))}
	}

	return steps, nil
}

// versions finds a template's versions. They are nil when it isn't in the
// settings and the application didn't find it either.
func (s *Service) versions(ctx context.Context, name string) (map[string]Template, error) {
	if s.cfg.FindTemplate != nil {
		found, err := s.cfg.FindTemplate(ctx, name)
		if err != nil {
			return nil, fmt.Errorf("payamak: the template %q couldn't be read: %w", name, err)
		}
		if len(found) > 0 {
			return found, nil
		}
	}

	return s.cfg.Templates[name], nil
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

func missingSender(p provider) result {
	return reject(strings.ToUpper(p.name) + "_SENDER isn't set")
}

// try sends a message through one provider. When the answer is missing, it asks
// the provider what became of the message, if the provider can tell.
func (s *Service) try(ctx context.Context, step step) result {
	p, d := step.provider, step.delivery
	if caller, ok := p.custom.(Caller); ok && d.Voice {
		return custom(caller.Call(ctx, d))
	}
	if p.custom != nil {
		return custom(p.custom.Send(ctx, d))
	}

	api := p.api(&s.cfg, d.Voice)
	send, needsSender := p.text, p.needsSender
	switch {
	case d.Voice:
		send, needsSender = p.call, false
	case d.Template != "":
		send, needsSender = p.template, p.templatesNeedSender
	}
	if send == nil {
		return reject(p.name + " sends only templates")
	}
	if needsSender && api.Sender == "" {
		return missingSender(p)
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
