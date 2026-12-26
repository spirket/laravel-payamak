// Package payamaktest records an application's text messages in a test, in
// place of sending them:
//
//	client := laraveltest.New(t, bootstrap.Options())
//	sms := payamaktest.New(t, client)
//
//	client.Post("/orders", order).AssertOK()
//
//	sms.AssertSent(func(sent payamaktest.Sent) bool { return sent.To == "09121234567" })
//
// [Fake.Fail], [Fake.Refuse], and [Fake.LoseAnswer] test what the application
// does when a provider has a problem.
package payamaktest

import (
	"context"
	"errors"
	"slices"
	"strconv"
	"sync"
	"testing"

	"github.com/spirket/laravel-payamak"
	"go.laravel.com"
)

// Sent is a message that was accepted.
type Sent struct {
	// Provider is the provider that accepted it.
	Provider string
	// To is the number, such as 09121234567.
	To string
	// Message is what the application sent.
	Message payamak.Message
}

// Fake records messages. A message still fails when its number or its template
// is wrong.
type Fake struct {
	t       testing.TB
	mu      sync.Mutex
	sent    []Sent
	answers map[string]error
}

// all is the key for every provider.
const all = "*"

// New records the messages of the application that client tests.
func New(t testing.TB, client interface{ Context() context.Context }) *Fake {
	fake := &Fake{t: t, answers: map[string]error{}}
	laravel.ServicesOf[*payamak.Service](client.Context()).Fake(fake.answer)

	return fake
}

func (f *Fake) answer(provider string, message payamak.Message, d payamak.Delivery) (string, error) {
	f.mu.Lock()
	defer f.mu.Unlock()
	for _, name := range []string{provider, all} {
		if err, ok := f.answers[name]; ok {
			return "", err
		}
	}
	f.sent = append(f.sent, Sent{Provider: provider, To: d.To, Message: message})

	return strconv.FormatInt(d.ID, 10), nil
}

// Fail makes these providers reject messages, or every provider when there are
// none. Failover then goes on to the next one.
func (f *Fake) Fail(providers ...string) *Fake {
	return f.set(payamak.Rejected("the test's provider failed"), providers)
}

// Refuse makes these providers answer that the number is the problem.
func (f *Fake) Refuse(providers ...string) *Fake {
	return f.set(payamak.Refused("the test's provider refused the number"), providers)
}

// LoseAnswer makes these providers take messages without an answer, as in a
// timeout.
func (f *Fake) LoseAnswer(providers ...string) *Fake {
	return f.set(errors.New("the test's provider didn't answer"), providers)
}

// Work makes every provider accept messages again.
func (f *Fake) Work() *Fake {
	f.mu.Lock()
	defer f.mu.Unlock()
	clear(f.answers)

	return f
}

func (f *Fake) set(err error, providers []string) *Fake {
	f.mu.Lock()
	defer f.mu.Unlock()
	if len(providers) == 0 {
		providers = []string{all}
	}
	for _, name := range providers {
		f.answers[name] = err
	}

	return f
}

// Sent returns the accepted messages, in order.
func (f *Fake) Sent() []Sent {
	f.mu.Lock()
	defer f.mu.Unlock()

	return slices.Clone(f.sent)
}

// AssertSent fails the test unless match accepts one of the messages.
func (f *Fake) AssertSent(match func(sent Sent) bool) {
	f.t.Helper()
	if sent := f.Sent(); !slices.ContainsFunc(sent, match) {
		f.t.Errorf("no text message matches. The application sent %+v", sent)
	}
}

// AssertSentCount fails the test unless this many messages were sent.
func (f *Fake) AssertSentCount(count int) {
	f.t.Helper()
	if sent := f.Sent(); len(sent) != count {
		f.t.Errorf("the application sent %d text messages, not %d: %+v", len(sent), count, sent)
	}
}

// AssertNothingSent fails the test if a message was sent.
func (f *Fake) AssertNothingSent() {
	f.t.Helper()
	f.AssertSentCount(0)
}
