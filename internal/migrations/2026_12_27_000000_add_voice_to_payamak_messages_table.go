package migrations

import (
	"context"

	"go.laravel.com/schema"
)

func addVoiceToPayamakMessagesTable(ctx context.Context) error {
	return schema.Alter(ctx, "payamak_messages", func(table *schema.Blueprint) {
		table.Boolean("voice").Default(false)
	})
}
