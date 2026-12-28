package payamak

import (
	"context"
	"encoding/json/v2"
	"errors"
	"fmt"
	"strconv"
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

// recorder stores messages and dispatches the event of each. They are out by now,
// so a mistake here is only reported: an error would make the queue send them
// again.
type recorder struct {
	store   bool
	waiting []record
	// since is when the first waiting message came.
	since time.Time
	// failed counts the rows in a row that weren't stored, and unreported all of
	// them that weren't reported, with the last error.
	failed, unreported int
	reported           bool
	err                error
}

func (s operation) recorder() *recorder { return &recorder{store: s.cfg.Store} }

// record stores one message.
func (s operation) record(ctx context.Context, record record) {
	recorder := s.recorder()
	recorder.add(ctx, record)
	recorder.finish(ctx)
}

// add keeps a message until there are a hundred, or a second has passed. A long
// list can stop in the middle, such as when a deploy kills the worker, and what was
// sent until then must be known.
func (r *recorder) add(ctx context.Context, record record) {
	if len(r.waiting) == 0 {
		r.since = time.Now()
	}
	r.waiting = append(r.waiting, record)
	if len(r.waiting) == 100 || time.Since(r.since) >= time.Second {
		r.flush(ctx)
	}
}

// finish records the messages that still wait.
func (r *recorder) finish(ctx context.Context) {
	r.flush(ctx)
	if r.unreported > 0 {
		laravel.Report(context.WithoutCancel(ctx), notStored(strconv.Itoa(r.unreported)+" more messages", r.err))
	}
}

func (r *recorder) flush(ctx context.Context) {
	ctx = context.WithoutCancel(ctx)
	records := r.waiting
	r.waiting = nil
	if r.store && len(records) > 0 {
		r.storeAll(ctx, records)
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

// storeAll stores the messages together, or one by one when the database refuses
// one of them. After three refused rows in a row, the table is the problem, so
// the rest aren't tried one by one. Only the first mistake has its own report.
func (r *recorder) storeAll(ctx context.Context, records []record) {
	err := store(ctx, records...)
	if err == nil {
		r.failed = 0
		return
	}
	for i, one := range records {
		if len(records) > 1 {
			if r.failed >= 3 {
				r.unreported += len(records) - i
				return
			}
			err = store(ctx, one)
		}
		if err == nil {
			r.failed = 0
			continue
		}
		r.failed++
		r.err = err
		if r.reported {
			r.unreported++
			continue
		}
		r.reported = true
		laravel.Report(ctx, notStored("a message", err))
	}
}

func notStored(what string, err error) error {
	return fmt.Errorf("payamak: %s couldn't be stored in %s. Run payamak:publish migrations and then migrate, or set PAYAMAK_STORE=false: %w", what, table, err)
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
