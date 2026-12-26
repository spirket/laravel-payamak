package payamak

import (
	"context"
	"fmt"
	"log/slog"
	"maps"
	"slices"
	"strings"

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
	if send == nil {
		return reject(p.name + " sends only templates")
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
