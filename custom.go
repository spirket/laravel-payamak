package payamak

import (
	"context"
	"log/slog"
	"strconv"
	"time"
)

// Provider sends messages through a service that this package doesn't have. Add
// it to [Config.Providers].
//
// Send returns the provider's number for the message once it accepts it. When
// the provider certainly didn't send the message, return the error of
// [Rejected], and failover goes on. When the number is the problem, return the
// error of [Refused]. After any other error, the message counts as one that may
// have been sent.
type Provider interface {
	Send(ctx context.Context, delivery Delivery) (id string, err error)
}

// Caller is a [Provider] that can also make voice calls. Without it, a call
// skips the provider.
type Caller interface {
	Provider
	// Call reads the text or the template to the person who answers. Its answers
	// are those of Send.
	Call(ctx context.Context, delivery Delivery) (id string, err error)
}

// ProviderFunc makes a [Provider] of a function.
type ProviderFunc func(ctx context.Context, delivery Delivery) (id string, err error)

// Send calls f.
func (f ProviderFunc) Send(ctx context.Context, delivery Delivery) (string, error) {
	return f(ctx, delivery)
}

// Delivery is a message as one provider gets it.
type Delivery struct {
	// ID stays the same when a queued message is tried again.
	ID int64
	// To is the number, such as 09121234567.
	To string
	// Text is the message's text. It is empty when the message has a Template.
	Text string
	// Template is the template's own name or number at the provider.
	Template string
	// Params has the template's values, in order.
	Params []Param
	// Voice says that this is a voice call.
	Voice bool
	// At is when the provider should send the message. It is zero for now, and
	// always for your own provider.
	At time.Time
}

// Param is one value of a template.
type Param struct{ Name, Value string }

func values(d Delivery) []string {
	values := make([]string, len(d.Params))
	for i, param := range d.Params {
		values[i] = param.Value
	}

	return values
}

// named returns a template's values by their names.
func named(d Delivery) map[string]string {
	named := make(map[string]string, len(d.Params))
	for _, param := range d.Params {
		named[param.Name] = param.Value
	}

	return named
}

// resultError is a [Provider]'s answer that isn't a success.
type resultError struct{ result }

func (e *resultError) Error() string { return e.reason }

// Rejected returns the error of a message that the provider didn't send, and
// that another provider can. The reason goes to the log. The failure says what
// kind it is, such as [FailureNoCredit]. Without one it is [FailureRejected].
func Rejected(reason string, failure ...Failure) error {
	return &resultError{reject(reason, failure...)}
}

// Refused returns the error of a message that no provider should send, because
// the number is wrong or its owner blocked messages like this one.
func Refused(reason string) error { return &resultError{refuse(reason)} }

func custom(id string, err error) result {
	if err == nil {
		return sent(id)
	}
	if answer, ok := err.(*resultError); ok {
		return answer.result
	}

	return unsure(err.Error())
}

// fake is the provider that sends nothing.
func fake(answer string) Provider {
	return ProviderFunc(func(ctx context.Context, d Delivery) (string, error) {
		args := []any{"to", d.To}
		if d.Template == "" {
			args = append(args, "text", d.Text)
		} else {
			vars := make([]any, len(d.Params))
			for i, param := range d.Params {
				vars[i] = slog.String(param.Name, param.Value)
			}
			args = append(args, "template", d.Template, slog.Group("vars", vars...))
		}
		if !d.At.IsZero() {
			args = append(args, "at", d.At)
		}
		if d.Voice {
			args = append(args, "voice", true)
		}
		slog.InfoContext(ctx, "PAYAMAK_PROVIDER is fake, so this text message was only written here.", args...)

		switch answer {
		case "failed":
			return "", Rejected("PAYAMAK_FAKE_RESULT is failed")
		case "unconfirmed":
			return "", &resultError{unsure("PAYAMAK_FAKE_RESULT is unconfirmed")}
		default:
			return strconv.FormatInt(d.ID, 10), nil
		}
	})
}
