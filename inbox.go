package payamak

import (
	"encoding/json/jsontext"
	"time"

	"go.laravel.com/web"
)

// inboxMessage is a stored message in the answer of [Inbox].
type inboxMessage struct {
	ID       int64   `json:"id"`
	To       string  `json:"to"`
	Text     *string `json:"text"`
	Template *string `json:"template"`
	// Vars are the template's values, or null.
	Vars       jsontext.Value `json:"vars"`
	Voice      bool           `json:"voice"`
	Status     string         `json:"status"`
	Provider   *string        `json:"provider"`
	ProviderID *string        `json:"provider_id"`
	Error      *string        `json:"error"`
	CreatedAt  time.Time      `json:"created_at"`
}

// Inbox answers with the newest stored messages in JSON. The package adds no
// route for it, so your application chooses the address and who can open it: the
// messages can have login codes.
//
//	route.Get("/payamak", payamak.Inbox)
func Inbox(r *web.Request) *web.Response {
	stored, err := latestMessages(r, 50)
	if err != nil {
		return web.Fail(err)
	}
	messages := make([]inboxMessage, len(stored))
	for i, row := range stored {
		messages[i] = inboxMessage{
			ID: row.ID, To: row.To, Text: row.Text, Template: row.Template, Voice: row.Voice, Status: row.Status,
			Provider: row.Provider, ProviderID: row.ProviderID, Error: row.Error, CreatedAt: row.CreatedAt.UTC().Truncate(time.Second),
		}
		if row.Vars != nil {
			messages[i].Vars = jsontext.Value(*row.Vars)
		}
	}

	return web.JSON(map[string]any{"data": messages}).WithHeader("Cache-Control", "no-store")
}
