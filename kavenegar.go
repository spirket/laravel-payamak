package payamak

import (
	"context"
	"net/http"
	"net/url"
	"slices"
	"strconv"
	"strings"
)

// A template's values, and how many spaces Kavenegar takes in each.
var (
	kavenegarTokens = []string{"token", "token2", "token3", "token10", "token20"}
	kavenegarSpaces = []int{0, 0, 0, 5, 8}
)

// https://kavenegar.com/rest.html
var kavenegar = provider{
	name:       Kavenegar,
	url:        "https://api.kavenegar.com/v1",
	key:        "API_KEY",
	positional: true,
	text:       kavenegarText,
	template: func(ctx context.Context, api api, d Delivery) result {
		form := url.Values{"receptor": {d.To}, "template": {d.Template}}
		for i, param := range d.Params {
			if own := slices.Index(kavenegarTokens, param.Name); own >= 0 {
				i = own
			} else if i > 2 {
				return reject("the template's values after the third need the names token10 and token20")
			}
			form.Set(kavenegarTokens[i], kavenegarValue(param.Value, kavenegarSpaces[i]))
		}

		return kavenegarSend(ctx, api, "/verify/lookup.json", form)
	},
	// Kavenegar doesn't send a localid twice. It returns the first message.
	confirm: func(ctx context.Context, api api, d Delivery) result {
		if d.Template != "" {
			return unsure("")
		}

		return repeated(kavenegarText(ctx, api, d))
	},
}

func kavenegarText(ctx context.Context, api api, d Delivery) result {
	form := url.Values{"receptor": {d.To}, "message": {d.Text}, "localid": {strconv.FormatInt(d.ID, 10)}}
	if api.Sender != "" {
		form.Set("sender", api.Sender)
	}

	return kavenegarSend(ctx, api, "/sms/send.json", form)
}

// kavenegarValue puts no-break spaces in a value with more spaces than Kavenegar
// takes. They look the same on a phone, and with normal ones the message is
// sure to be refused.
func kavenegarValue(value string, spaces int) string {
	words := strings.Fields(value)
	if len(words)-1 > spaces {
		return strings.Join(words, "\u00a0")
	}

	return strings.Join(words, " ")
}

func kavenegarSend(ctx context.Context, api api, path string, form url.Values) result {
	answer, status, failure := api.form[struct {
		Return *struct {
			Status  int    `json:"status"`
			Message scalar `json:"message"`
		} `json:"return"`
		Entries []struct {
			MessageID  scalar `json:"messageid"`
			Status     int    `json:"status"`
			StatusText scalar `json:"statustext"`
		} `json:"entries"`
	}](ctx, "/"+url.PathEscape(api.Key)+path, form)
	if failure != nil {
		return *failure
	}
	if answer.Return == nil {
		return fromStatus(status)
	}

	code := answer.Return.Status
	reason := answered(string(answer.Return.Message), strconv.Itoa(code))
	switch {
	case code == 411:
		return refuse(reason)
	case code == 431:
		return reject(answered("a value of the template has a space, a line break, or an underscore. A value with spaces needs %token10 or %token20 in the template", "431"))
	case code >= 500:
		return unsure(reason)
	case code != http.StatusOK:
		return reject(reason)
	case len(answer.Entries) == 0 || answer.Entries[0].MessageID == "":
		return fromStatus(status)
	}

	entry := answer.Entries[0]
	reason = answered(string(entry.StatusText), strconv.Itoa(entry.Status))
	switch entry.Status {
	case 6, 11, 13, 100:
		return reject(reason)
	case 14:
		return refuse(reason)
	default:
		return sent(string(entry.MessageID))
	}
}
