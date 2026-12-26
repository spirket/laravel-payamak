package payamak

import (
	_ "embed"
	"html/template"
	"strings"

	"go.laravel.com/web"
)

//go:embed inbox.html
var inboxHTML string

var inboxPage = template.Must(template.New("inbox").Parse(inboxHTML))

// inbox shows the newest messages.
func inbox(r *web.Request) *web.Response {
	messages, err := latestMessages(r, 50)
	if err != nil {
		return web.Fail(err)
	}
	var page strings.Builder
	if err := inboxPage.Execute(&page, messages); err != nil {
		return web.Fail(err)
	}

	return web.HTML(page.String()).WithHeader("Cache-Control", "no-store")
}
