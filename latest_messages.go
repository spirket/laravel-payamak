package payamak

import (
	"context"
	"time"

	"go.laravel.com/db"
)

// storedMessage is a row of the stored messages.
type storedMessage struct {
	ID         int64
	To         string
	Text       *string
	Template   *string
	Vars       *string
	Voice      bool
	Status     string
	Provider   *string
	ProviderID *string
	Error      *string
	CreatedAt  time.Time
}

// latestMessages reads the newest stored messages.
func latestMessages(ctx context.Context, limit int) ([]storedMessage, error) {
	return db.Table(table).OrderByDesc("id").Limit(limit).Get[storedMessage](ctx)
}
