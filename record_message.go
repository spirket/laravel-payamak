package payamak

import (
	"context"
	"encoding/json/v2"
	"errors"
	"fmt"
	"time"

	"go.laravel.com"
	"go.laravel.com/db"
	"go.laravel.com/event"
	"go.laravel.com/schema"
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

var voiceMigration = db.Migration{Name: "2026_12_27_000000_add_voice_to_payamak_messages_table", Run: func(ctx context.Context) error {
	return schema.Alter(ctx, table, func(table *schema.Blueprint) {
		table.Boolean("voice").Default(false)
	})
}}

// record stores the message and dispatches its event. The message is out by
// now, so a mistake here is only reported: an error would make the queue send
// the message again.
func (s *Service) record(ctx context.Context, to string, message Message, receipt Receipt, err error) {
	ctx = context.WithoutCancel(ctx)
	if s.cfg.Store {
		if err := store(ctx, to, message, receipt, err); err != nil {
			laravel.Report(ctx, fmt.Errorf("payamak: a message couldn't be stored in %s. Run the migrations, or set PAYAMAK_STORE=false: %w", table, err))
		}
	}

	var happened any = MessageSent{To: to, Message: message, Receipt: receipt}
	if err != nil {
		happened = MessageFailed{To: to, Message: message, Err: err}
	}
	if err := event.Dispatch(ctx, happened); err != nil {
		laravel.Report(ctx, fmt.Errorf("payamak: a listener failed: %w", err))
	}
}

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
	if message.Voice {
		row["voice"] = true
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
