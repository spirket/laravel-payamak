package payamak

import (
	"context"
	"encoding/json/v2"
	"net/http"
	"net/url"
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
	text: func(ctx context.Context, api api, d Delivery) result {
		return amootSend(ctx, api, "/SendSimple", url.Values{
			// A time in the past sends the message now. This one is the documentation's.
			"SendDateTime":   {"2020-01-01 12:00:00"},
			"SMSMessageText": {d.Text},
			"LineNumber":     {api.Sender},
			"Mobiles":        {d.To[1:]},
		})
	},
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

		return amootSend(ctx, api, path, form)
	},
}

// amootMessage reads one message, or the first one of a list.
type amootMessage struct {
	ID     scalar `json:"MessageID"`
	Status scalar `json:"Status"`
}

// UnmarshalJSON implements [json.Unmarshaler].
func (m *amootMessage) UnmarshalJSON(data []byte) error {
	type message amootMessage
	ignoreCase := json.MatchCaseInsensitiveNames(true)
	switch data[0] {
	case '{':
		return json.Unmarshal(data, (*message)(m), ignoreCase)
	case '[':
		var list []message
		if err := json.Unmarshal(data, &list, ignoreCase); err != nil {
			return err
		}
		if len(list) > 0 {
			*m = amootMessage(list[0])
		}
	}

	return nil
}

func amootSend(ctx context.Context, api api, path string, form url.Values) result {
	answer, status, failure := api.header("Authorization", api.Key).form[struct {
		Status scalar       `json:"Status"`
		Data   amootMessage `json:"Data"`
	}](ctx, path, form)
	if failure != nil {
		return *failure
	}

	state := answer.Status
	if state == "Success" && answer.Data.Status != "" {
		state = answer.Data.Status
	}
	switch {
	case state == "" || state == "Success" && answer.Data.ID == "":
		return fromStatus(status)
	case state == "Success":
		return sent(string(answer.Data.ID))
	case status >= http.StatusInternalServerError:
		return unsure(answered(string(state), strconv.Itoa(status)))
	default:
		return reject("the message's status is " + string(state))
	}
}
