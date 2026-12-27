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
// [Fake.Fail], [Fake.FailWith], [Fake.Refuse], and [Fake.LoseAnswer] test what the application
// does when a provider has a problem.
package payamaktest

import (
	"context"
	"errors"
	"slices"
	"strconv"
	"sync"
	"testing"
	"time"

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
	// At is when the provider should send it. It is zero for now.
	At time.Time
}

// Fake records messages. A message still fails when its number or its template
// is wrong.
type Fake struct {
	t       testing.TB
	mu      sync.Mutex
	sent    []Sent
	answers map[string]answer

	status   payamak.DeliveryStatus
	balance  payamak.Balance
	received []payamak.ReceivedMessage
}

// answer is what a provider does in place of accepting a message.
type answer struct {
	err     error
	failure payamak.Failure
}

// all is the key for every provider.
const all = "*"

// New records the messages of the application that client tests.
func New(t testing.TB, client interface{ Context() context.Context }) *Fake {
	fake := &Fake{t: t, answers: map[string]answer{}, status: payamak.DeliveryDelivered}
	service := laravel.ServicesOf[*payamak.Service](client.Context())
	service.Fake(fake.answer)
	service.FakeReads(reader{fake})

	return fake
}

func (f *Fake) answer(provider string, message payamak.Message, d payamak.Delivery) (string, error) {
	f.mu.Lock()
	defer f.mu.Unlock()
	for _, name := range []string{provider, all} {
		if answer, ok := f.answers[name]; ok {
			return "", answer.err
		}
	}
	f.sent = append(f.sent, Sent{Provider: provider, To: d.To, Message: message, At: d.At})

	return strconv.FormatInt(d.ID, 10), nil
}

// Fail makes these providers reject messages, or every provider when there are
// none. Failover then goes on to the next one.
func (f *Fake) Fail(providers ...string) *Fake {
	return f.FailWith(payamak.FailureRejected, providers...)
}

// FailWith is [Fake.Fail] with the kind of failure, such as
// [payamak.FailureNoCredit].
func (f *Fake) FailWith(failure payamak.Failure, providers ...string) *Fake {
	return f.set(payamak.Rejected("the test's provider failed", failure), failure, providers)
}

// Refuse makes these providers answer that the number is the problem.
func (f *Fake) Refuse(providers ...string) *Fake {
	return f.set(payamak.Refused("the test's provider refused the number"), payamak.FailureRefused, providers)
}

// LoseAnswer makes these providers take messages without an answer, as in a
// timeout.
func (f *Fake) LoseAnswer(providers ...string) *Fake {
	return f.set(errors.New("the test's provider didn't answer"), payamak.FailureNoAnswer, providers)
}

// Work makes every provider accept messages again.
func (f *Fake) Work() *Fake {
	f.mu.Lock()
	defer f.mu.Unlock()
	clear(f.answers)

	return f
}

func (f *Fake) set(err error, failure payamak.Failure, providers []string) *Fake {
	f.mu.Lock()
	defer f.mu.Unlock()
	if len(providers) == 0 {
		providers = []string{all}
	}
	for _, name := range providers {
		f.answers[name] = answer{err, failure}
	}

	return f
}

// Report makes [payamak.Status] answer this for every message. It answers
// [payamak.DeliveryDelivered] otherwise.
func (f *Fake) Report(status payamak.DeliveryStatus) *Fake {
	f.mu.Lock()
	defer f.mu.Unlock()
	f.status = status

	return f
}

// Credit makes [payamak.Credit] answer this for every provider.
func (f *Fake) Credit(balance payamak.Balance) *Fake {
	f.mu.Lock()
	defer f.mu.Unlock()
	f.balance = balance

	return f
}

// Receive makes [payamak.Received] answer these messages, once.
func (f *Fake) Receive(messages ...payamak.ReceivedMessage) *Fake {
	f.mu.Lock()
	defer f.mu.Unlock()
	f.received = append(f.received, messages...)

	return f
}

// reader answers the application's questions with what the test set.
type reader struct{ fake *Fake }

func (r reader) Status(receipt payamak.Receipt) (payamak.DeliveryStatus, error) {
	r.fake.mu.Lock()
	defer r.fake.mu.Unlock()

	return r.fake.status, r.fake.problem(receipt.Provider)
}

func (r reader) Credit(provider string) (payamak.Balance, error) {
	r.fake.mu.Lock()
	defer r.fake.mu.Unlock()

	return r.fake.balance, r.fake.problem(provider)
}

func (r reader) Received(provider string) ([]payamak.ReceivedMessage, error) {
	r.fake.mu.Lock()
	defer r.fake.mu.Unlock()
	if err := r.fake.problem(provider); err != nil {
		return nil, err
	}
	received := r.fake.received
	r.fake.received = nil

	return received, nil
}

// problem is the error of a provider that the test made fail.
func (f *Fake) problem(provider string) error {
	for _, name := range []string{provider, all} {
		if answer, ok := f.answers[name]; ok {
			return &payamak.RequestError{Provider: provider, Reason: answer.err.Error(), Failure: answer.failure}
		}
	}

	return nil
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
