package payamak

import (
	"context"
	"encoding/json/v2"
	"net/http"
	"net/url"
	"slices"
	"strconv"
	"strings"
)

// kavenegarTokens has the names of a template's values, for Najva too.
var kavenegarTokens = []string{"token", "token2", "token3", "token10", "token20"}

// https://kavenegar.com/rest.html
var kavenegar = provider{
	name:       Kavenegar,
	url:        "https://api.kavenegar.com/v1",
	key:        "API_KEY",
	positional: true,
	text:       kavenegarText,
	template: func(ctx context.Context, api api, d Delivery) result {
		form, failure := kavenegarTemplate(d, []int{0, 0, 0, 5, 8})
		if failure != nil {
			return *failure
		}

		return kavenegarSend(ctx, api, "/verify/lookup.json", form)
	},
	callsWithTemplates: true,
	call: func(ctx context.Context, api api, d Delivery) result {
		if d.Template == "" {
			return kavenegarText(ctx, api, d)
		}
		form, failure := kavenegarTemplate(d, []int{0, 0, 0, 5, 8})
		if failure != nil {
			return *failure
		}
		form.Set("type", "call")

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
	if d.Voice {
		return kavenegarSend(ctx, api, "/call/maketts.json", form)
	}
	if api.Sender != "" {
		form.Set("sender", api.Sender)
	}

	return kavenegarSend(ctx, api, "/sms/send.json", form)
}

// kavenegarTemplate has a template's request. spaces says how many spaces the
// provider takes in each of kavenegarTokens.
func kavenegarTemplate(d Delivery, spaces []int) (url.Values, *result) {
	form := url.Values{"receptor": {d.To}, "template": {d.Template}}
	for i, param := range d.Params {
		if own := slices.Index(kavenegarTokens, param.Name); own >= 0 {
			i = own
		} else if i > 2 {
			failure := reject("the template's values after the third need the names token10 and token20")

			return nil, &failure
		}
		form.Set(kavenegarTokens[i], kavenegarValue(param.Value, spaces[i]))
	}

	return form, nil
}

// kavenegarValue puts no-break spaces in a value with more spaces than the provider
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
	return kavenegarResult(api.form[kavenegarAnswer](ctx, "/"+url.PathEscape(api.Key)+path, form))
}

type kavenegarAnswer struct {
	Return *struct {
		Status  int    `json:"status"`
		Message scalar `json:"message"`
	} `json:"return"`
	Entries kavenegarEntries `json:"entries"`
}

// kavenegarEntries is a list, or one message without a list, as a call has it.
type kavenegarEntries []struct {
	MessageID  scalar `json:"messageid"`
	Status     int    `json:"status"`
	StatusText scalar `json:"statustext"`
}

// UnmarshalJSON implements [json.Unmarshaler].
func (e *kavenegarEntries) UnmarshalJSON(data []byte) error {
	if data[0] == '{' {
		data = slices.Concat([]byte("["), data, []byte("]"))
	}
	type plain kavenegarEntries

	return json.Unmarshal(data, (*plain)(e), json.MatchCaseInsensitiveNames(true))
}

func kavenegarResult(answer kavenegarAnswer, status int, failure *result) result {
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
	if entry.MessageID == "0" {
		return refuse(reason)
	}
	switch entry.Status {
	case 6, 11, 13, 100:
		return reject(reason)
	case 14:
		return refuse(reason)
	default:
		return sent(string(entry.MessageID))
	}
}
