package migrations

import (
	"context"

	"go.laravel.com/schema"
)

func createPayamakMessagesTable(ctx context.Context) error {
	return schema.Create(ctx, "payamak_messages", func(table *schema.Blueprint) {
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
}
