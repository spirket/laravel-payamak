package payamak

import (
	"context"
	"strconv"
	"strings"
	"time"

	"go.laravel.com"
)

// DeliveryStatus is what became of a message after a provider accepted it.
type DeliveryStatus string

// The providers have more kinds than these. The guide says what each means.
const (
	// DeliveryPending means that the provider still has the message, or that it waits for
	// its time.
	DeliveryPending DeliveryStatus = "pending"
	// DeliverySent means that the operator has the message.
	DeliverySent DeliveryStatus = "sent"
	// DeliveryDelivered means that the phone got the message.
	DeliveryDelivered DeliveryStatus = "delivered"
	// DeliveryUndelivered means that the operator had the message and the phone
	// didn't get it.
	DeliveryUndelivered DeliveryStatus = "undelivered"
	// DeliveryBlocked means that the number's owner blocked messages like this one.
	DeliveryBlocked DeliveryStatus = "blocked"
	// DeliveryFailed means that the message never went out, or was canceled.
	DeliveryFailed DeliveryStatus = "failed"
	// DeliveryUnknown means that the provider doesn't know, such as for an old
	// message.
	DeliveryUnknown DeliveryStatus = "unknown"
)

// Balance is what is left in an account.
type Balance struct {
	Amount float64
	// Unit is "rial", "toman", or "messages". It is empty when the provider's
	// documentation doesn't say.
	Unit string
}

// ReceivedMessage is a message that someone sent to your line.
type ReceivedMessage struct {
	// ID is the provider's number for the message. It is empty when the provider
	// gives none.
	ID string
	// From is the number, such as 09121234567. A number that isn't a mobile's
	// stays as the provider writes it.
	From string
	// To is your line.
	To   string
	Text string
	// At is when the provider got it. It is zero when the provider's time can't be
	// read.
	At time.Time
}

// Status asks a message's provider what became of it. The error is an
// [*InvalidError] when the provider has no reports, or a [*RequestError].
func Status(ctx context.Context, receipt Receipt) (DeliveryStatus, error) {
	return ask(ctx, receipt.Provider, "delivery reports", FakeReader.Status, receipt, func(p provider) func(context.Context, api) (DeliveryStatus, *result) {
		if p.status == nil {
			return nil
		}

		return func(ctx context.Context, api api) (DeliveryStatus, *result) { return p.status(ctx, api, receipt.ID) }
	})
}

// Credit asks a provider what is left in your account. The error is an
// [*InvalidError] when the provider can't tell, or a [*RequestError].
func Credit(ctx context.Context, provider string) (Balance, error) {
	return ask(ctx, provider, "credit", FakeReader.Credit, provider, creditOf)
}

// Received asks a provider for the messages that people sent to your line. Some
// providers give each message only once, so store what you get. The guide says
// which. The error is an [*InvalidError] when the provider can't tell, or a
// [*RequestError].
func Received(ctx context.Context, provider string) ([]ReceivedMessage, error) {
	return ask(ctx, provider, "received messages", FakeReader.Received, provider, receivedOf)
}

func creditOf(p provider) func(context.Context, api) (Balance, *result) { return p.credit }

func receivedOf(p provider) func(context.Context, api) ([]ReceivedMessage, *result) {
	return p.received
}

// FakeReader answers [Status], [Credit], and [Received] for every provider in a
// test.
type FakeReader interface {
	Status(receipt Receipt) (DeliveryStatus, error)
	Credit(provider string) (Balance, error)
	Received(provider string) ([]ReceivedMessage, error)
}

// ask asks one provider a question that changes nothing. question returns nil
// when the provider can't answer it, and subject names it.
func ask[Q, A any](
	ctx context.Context, name, subject string, fake func(FakeReader, Q) (A, error), about Q,
	question func(provider) func(context.Context, api) (A, *result),
) (A, error) {
	var none A
	service := laravel.ServicesOf[*Service](ctx)
	if err := service.cfg.checkProvider(name); err != nil {
		return none, &InvalidError{Reason: strings.TrimPrefix(err.Error(), "payamak: ")}
	}
	if reader := service.reader.Load(); reader != nil {
		return fake(*reader, about)
	}
	if name == Fake {
		return fake(devReader{}, about)
	}

	p, _ := service.cfg.provider(name)
	answer := question(p)
	if answer == nil {
		return none, &InvalidError{Reason: "this package can't ask " + name + " for " + subject}
	}
	got, failure := answer(ctx, p.api(&service.cfg, false))
	if failure != nil {
		if err := ctx.Err(); err != nil {
			return none, err
		}

		return none, &RequestError{Provider: name, Reason: failure.reason}
	}

	return got, nil
}

// devReader answers for [Fake].
type devReader struct{}

func (devReader) Status(Receipt) (DeliveryStatus, error)     { return DeliveryDelivered, nil }
func (devReader) Credit(string) (Balance, error)             { return Balance{}, nil }
func (devReader) Received(string) ([]ReceivedMessage, error) { return nil, nil }

// failed is a [reject] for the answer to a question.
func failed(reason string) *result {
	failure := reject(reason)

	return &failure
}

// unreadable is what [fromStatus] says of an answer to a question.
func unreadable(status int) *result {
	failure := fromStatus(status)

	return &failure
}

// balance reads an amount. Without one, the answer can't be read.
func balance(amount scalar, unit string, status int) (Balance, *result) {
	number, err := strconv.ParseFloat(string(amount), 64)
	if err != nil {
		return Balance{}, unreadable(status)
	}

	return Balance{Amount: number, Unit: unit}, nil
}

// received makes a message of what a provider says. Some providers give a
// message only once, so nothing here fails.
func received(id, from, to, text, at scalar) ReceivedMessage {
	message := ReceivedMessage{ID: string(id), From: string(from), To: string(to), Text: string(text), At: moment(string(at))}
	if number, err := normalize(message.From); err == nil {
		message.From = number
	}

	return message
}

// tehran has had no daylight saving time since 2022.
var tehran = time.FixedZone("Asia/Tehran", (3*60+30)*60)

// moment reads a Unix time or a date. A date without a zone is in Tehran's time.
func moment(text string) time.Time {
	if isNumber(text) {
		return time.Unix(number(text), 0).UTC()
	}
	if at, err := time.Parse(time.RFC3339, text); err == nil {
		return at.UTC()
	}
	if at, err := time.ParseInLocation(time.DateTime, strings.Replace(text, "T", " ", 1), tehran); err == nil {
		return at.UTC()
	}

	return time.Time{}
}
