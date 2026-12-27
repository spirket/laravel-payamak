// Package migrations has the migrations of the payamak_messages table, as
// payamak:publish copies them to an application. Only the package's own tests run
// them from here.
package migrations

import (
	"embed"

	"go.laravel.com/db"
)

// Files are the migrations' sources.
//
//go:embed 20*.go
var Files embed.FS

// All are the migrations, by the name of their file.
var All = []db.Migration{
	{Name: "2026_12_26_000000_create_payamak_messages_table", Run: createPayamakMessagesTable},
	{Name: "2026_12_27_000000_add_voice_to_payamak_messages_table", Run: addVoiceToPayamakMessagesTable},
}
