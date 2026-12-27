package payamak

import (
	"context"
	"encoding/json/v2"
	"strings"

	"go.laravel.com/notification"
)

// Notifiable gets notifications at a mobile number. An empty number skips the
// channel for that recipient.
type Notifiable interface {
	SMSNumber() string
}

// Message is a text or a template. A notification sends one through [Channel]:
//
//	return notification.Messages{
//		Channels: []any{payamak.Message{Text: "سفارش شما ارسال شد."}},
//	}, nil
type Message struct {
	// Text is the message's text, when it has no template.
	Text string `json:"text,omitzero"`
	// Template is a name in [Config.Templates].
	Template string `json:"template,omitzero"`
	// Vars has the values of the template's variables.
	Vars Vars `json:"vars,omitzero"`
	// Provider is the first provider to try, in place of the default one.
	Provider string `json:"provider,omitzero"`
	// Voice makes a voice call that reads the text or the template, in place of a
	// text message. Providers without voice calls are skipped.
	Voice bool `json:"voice,omitzero"`
	// ID lets a provider recognize a message that it already got. Each message
	// has a new one unless it is set. A queued message keeps its ID.
	ID int64 `json:"id,omitzero"`
}

// Validate finds a message without content.
func (m Message) Validate() error {
	hasText := strings.TrimSpace(m.Text) != ""
	switch {
	case m.Template != "" && m.Text != "":
		return &InvalidError{Reason: "a message has either a text or a template, not both"}
	case m.Template == "" && !hasText:
		return &InvalidError{Reason: "the message has no text"}
	}

	return nil
}

// MarshalJSON gives the message an ID before it is queued.
func (m Message) MarshalJSON() ([]byte, error) {
	type plain Message
	if m.ID == 0 {
		m.ID = newID()
	}

	return json.Marshal(plain(m), json.Deterministic(true))
}

// Channel sends the notifications that have a [Message]. The package registers
// it.
var Channel = notification.NewChannel("payamak", Notifiable.SMSNumber, func(ctx context.Context, number string, message Message) error {
	_, err := To(number).deliver(ctx, message)

	return err
})
