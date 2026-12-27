package payamak

import (
	"context"
	"strconv"
)

// https://ippanelcom.github.io/Edge-Document/
var ippanel = provider{
	name:                IPPanel,
	url:                 "https://edge.ippanel.com/v1",
	key:                 "API_KEY",
	needsSender:         true,
	templatesNeedSender: true,
	text: func(ctx context.Context, api api, d Delivery) result {
		return ippanelSend(ctx, api, map[string]any{
			"sending_type": "webservice",
			"from_number":  api.Sender,
			"message":      d.Text,
			"params":       map[string]any{"recipients": []string{"+98" + d.To[1:]}},
		})
	},
	template: func(ctx context.Context, api api, d Delivery) result {
		return ippanelSend(ctx, api, map[string]any{
			"sending_type": "pattern",
			"from_number":  api.Sender,
			"code":         d.Template,
			"recipients":   []string{"+98" + d.To[1:]},
			"params":       named(d),
		})
	},
	callsReadCodes: true,
	call: func(ctx context.Context, api api, d Delivery) result {
		return ippanelSend(ctx, api, map[string]any{
			"sending_type": "votp",
			"message":      d.Text,
			"params":       map[string]any{"recipients": []string{"+98" + d.To[1:]}},
		})
	},
}

func ippanelSend(ctx context.Context, api api, body any) result {
	answer, status, failure := api.header("Authorization", api.Key).json[struct {
		Data struct {
			IDs []scalar `json:"message_outbox_ids"`
		} `json:"data"`
		Meta *struct {
			Status  bool   `json:"status"`
			Message scalar `json:"message"`
		} `json:"meta"`
	}](ctx, "/api/send", body)
	if failure != nil {
		return *failure
	}

	switch {
	case answer.Meta == nil:
		return fromStatus(status)
	case !answer.Meta.Status && status < 500:
		return reject(answered(string(answer.Meta.Message), strconv.Itoa(status)))
	case !answer.Meta.Status:
		return unsure(answered(string(answer.Meta.Message), strconv.Itoa(status)))
	case len(answer.Data.IDs) == 0 || answer.Data.IDs[0] == "":
		return fromStatus(status)
	default:
		return sent(string(answer.Data.IDs[0]))
	}
}
