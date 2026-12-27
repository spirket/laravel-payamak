package payamak

import (
	"context"
	"encoding/json/v2"
	"errors"
	"fmt"
	"slices"
	"time"

	"go.laravel.com"
	"go.laravel.com/db"
	"go.laravel.com/event"
)

// table has the stored messages.
const table = "payamak_messages"

// record is a message that was tried, with what became of it.
type record struct {
	to       string
	message  Message
	receipt  Receipt
	attempts []Attempt
	err      error
}

// record stores the messages and dispatches the event of each. They are out by
// now, so a mistake here is only reported: an error would make the queue send
// them again.
func (s operation) record(ctx context.Context, records ...record) {
	ctx = context.WithoutCancel(ctx)
	if s.cfg.Store {
		for some := range slices.Chunk(records, 100) {
			err := store(ctx, some...)
			if err == nil {
				continue
			}
			// One row that the database refuses must not lose the others.
			for _, one := range some {
				if len(some) > 1 {
					err = store(ctx, one)
				}
				if err != nil {
					laravel.Report(ctx, fmt.Errorf("payamak: a message couldn't be stored in %s. Run payamak:publish migrations and then migrate, or set PAYAMAK_STORE=false: %w", table, err))
				}
			}
		}
	}

	for _, r := range records {
		var happened any = MessageSent{To: r.to, Message: r.message, Receipt: r.receipt, Attempts: r.attempts}
		if r.err != nil {
			happened = MessageFailed{To: r.to, Message: r.message, Err: r.err}
		}
		if err := event.Dispatch(ctx, happened); err != nil {
			laravel.Report(ctx, fmt.Errorf("payamak: a listener failed: %w", err))
		}
	}
}

// store adds a row for each message, in one query. It has its own savepoint, so
// a mistake here doesn't break a transaction that the messages are sent in.
func store(ctx context.Context, records ...record) error {
	rows := make([]db.Values, len(records))
	for i, r := range records {
		row, err := r.row()
		if err != nil {
			return err
		}
		rows[i] = row
	}

	return db.Transaction(ctx, func(ctx context.Context) error {
		return db.Table(table).Insert(ctx, rows...)
	})
}

// row has the same columns for a message that was sent and one that wasn't.
func (r record) row() (db.Values, error) {
	row := db.Values{"to": r.to, "status": "sent", "provider": nil, "provider_id": nil, "error": nil, "created_at": time.Now().UTC()}
	if r.message.Template == "" {
		row["text"] = r.message.Text
	} else {
		vars, err := json.Marshal(r.message.Vars, json.Deterministic(true))
		if err != nil {
			return nil, err
		}
		row["template"], row["vars"] = r.message.Template, string(vars)
	}
	if r.message.Voice {
		row["voice"] = true
	}
	if r.err == nil {
		row["provider"], row["provider_id"] = r.receipt.Provider, r.receipt.ID
	} else {
		row["status"], row["error"] = "failed", r.err.Error()
		if _, ok := errors.AsType[*UnconfirmedError](r.err); ok {
			row["status"] = "unconfirmed"
		}
	}

	return row, nil
}
