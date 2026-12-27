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

// https://hub.amootsoft.com/payamak/docs/
var amoot = provider{
	name:            Amoot,
	url:             "https://portal.amootsms.com/rest",
	key:             "API_KEY",
	numericTemplate: true,
	needsSender:     true,
	positional:      true,
	text:            first(amootTexts),
	many:            amootTexts,
	// The documentation has no limit.
	atOnce: 100,
	template: func(ctx context.Context, api api, d Delivery) result {
		text := strings.Join(values(d), ",")
		if strings.Count(text, ",") >= max(len(d.Params), 1) {
			return reject("a value of the template has a comma, which separates the values here")
		}
		path, form := "/SendWithPattern", url.Values{
			"Mobile":        {d.To[1:]},
			"PatternCodeID": {d.Template},
			"PatternValues": {text},
		}
		if api.Sender != "" && api.Sender != "public" {
			path = "/SendWithPatternOWN"
			form.Set("LineNumber", api.Sender)
		}

		return amootSend(ctx, api, []Delivery{d}, path, form)[0]
	},
}

func amootTexts(ctx context.Context, api api, ds []Delivery) []result {
	numbers := make([]string, len(ds))
	for i, d := range ds {
		numbers[i] = d.To[1:]
	}

	return amootSend(ctx, api, ds, "/SendSimple", url.Values{
		// A time in the past sends the message now. This one is the documentation's.
		"SendDateTime":   {"2020-01-01 12:00:00"},
		"SMSMessageText": {ds[0].Text},
		"LineNumber":     {api.Sender},
		"Mobiles":        {strings.Join(numbers, ",")},
	})
}

// amootMessages is a list, or one message without a list, as a template has it.
type amootMessages []amootMessage

type amootMessage struct {
	Mobile scalar `json:"Mobile"`
	ID     scalar `json:"MessageID"`
	Status scalar `json:"Status"`
}

// UnmarshalJSON implements [json.Unmarshaler].
func (m *amootMessages) UnmarshalJSON(data []byte) error {
	switch data[0] {
	case '{':
		data = slices.Concat([]byte("["), data, []byte("]"))
	case '[':
	default:
		return nil
	}
	type plain amootMessages

	return json.Unmarshal(data, (*plain)(m), json.MatchCaseInsensitiveNames(true))
}

func amootSend(ctx context.Context, api api, ds []Delivery, path string, form url.Values) []result {
	answer, status, failure := api.header("Authorization", api.Key).form[struct {
		Status scalar        `json:"Status"`
		Data   amootMessages `json:"Data"`
	}](ctx, path, form)
	if failure != nil {
		return forAll(ds, *failure)
	}

	results := make([]result, len(ds))
	for i, d := range ds {
		var message amootMessage
		if found := entryOf(ds, d, answer.Data, func(message amootMessage) bool { return isTo(message.Mobile, d) }); found != nil {
			message = *found
		}
		state := answer.Status
		if state == "Success" && message.Status != "" {
			state = message.Status
		}
		switch {
		case state == "" || state == "Success" && message.ID == "":
			results[i] = fromStatus(status)
		case state == "Success":
			results[i] = sent(string(message.ID))
		case status >= http.StatusInternalServerError:
			results[i] = unsure(answered(string(state), strconv.Itoa(status)))
		default:
			results[i] = reject("the message's status is " + string(state))
		}
	}

	return results
}
