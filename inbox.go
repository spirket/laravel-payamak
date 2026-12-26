package payamak

import (
	"context"
	_ "embed"
	"encoding/json/v2"
	"errors"
	"html/template"
	"strings"
	"time"

	"go.laravel.com/db"
	"go.laravel.com/schema"
	"go.laravel.com/web"
)

// table has the stored messages.
const table = "payamak_messages"

var migration = db.Migration{Name: "2026_12_26_000000_create_payamak_messages_table", Run: func(ctx context.Context) error {
	return schema.Create(ctx, table, func(table *schema.Blueprint) {
		table.ID()
		table.String("to")
		table.Text("text").Nullable()
		table.String("template").Nullable()
		table.Text("vars").Nullable()
		table.String("status")
		table.String("provider").Nullable()
		table.String("provider_id").Nullable()
		table.Text("error").Nullable()
		table.Timestamp("created_at").Index()
	})
}}

// store adds a row for the message. It has its own savepoint, so a mistake
// here doesn't break a transaction that the message is sent in.
func store(ctx context.Context, to string, message Message, receipt Receipt, err error) error {
	row := db.Values{"to": to, "status": "sent", "created_at": time.Now().UTC()}
	if message.Template == "" {
		row["text"] = message.Text
	} else {
		vars, err := json.Marshal(message.Vars, json.Deterministic(true))
		if err != nil {
			return err
		}
		row["template"], row["vars"] = message.Template, string(vars)
	}
	if err == nil {
		row["provider"], row["provider_id"] = receipt.Provider, receipt.ID
	} else {
		row["status"], row["error"] = "failed", err.Error()
		if _, ok := errors.AsType[*UnconfirmedError](err); ok {
			row["status"] = "unconfirmed"
		}
	}

	return db.Transaction(ctx, func(ctx context.Context) error {
		return db.Table(table).Insert(ctx, row)
	})
}

type inboxRow struct {
	To        string
	Text      *string
	Template  *string
	Vars      *string
	Status    string
	Provider  *string
	Error     *string
	CreatedAt time.Time
}

//go:embed inbox.html
var inboxHTML string

var inboxPage = template.Must(template.New("inbox").Parse(inboxHTML))

// inbox shows the newest messages.
func inbox(r *web.Request) *web.Response {
	rows, err := db.Table(table).OrderByDesc("id").Limit(50).Get[inboxRow](r)
	if err != nil {
		return web.Fail(err)
	}
	var page strings.Builder
	if err := inboxPage.Execute(&page, rows); err != nil {
		return web.Fail(err)
	}

	return web.HTML(page.String()).WithHeader("Cache-Control", "no-store")
}
