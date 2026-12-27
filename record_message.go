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
)

// table has the stored messages.
const table = "payamak_messages"

// record stores the message and dispatches its event. The message is out by
// now, so a mistake here is only reported: an error would make the queue send
// the message again.
func (s operation) record(ctx context.Context, to string, message Message, receipt Receipt, attempts []Attempt, err error) {
	ctx = context.WithoutCancel(ctx)
	if s.cfg.Store {
		if err := store(ctx, to, message, receipt, err); err != nil {
			laravel.Report(ctx, fmt.Errorf("payamak: a message couldn't be stored in %s. Run payamak:publish migrations and then migrate, or set PAYAMAK_STORE=false: %w", table, err))
		}
	}

	var happened any = MessageSent{To: to, Message: message, Receipt: receipt, Attempts: attempts}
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
