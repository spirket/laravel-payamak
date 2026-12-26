package payamak

import (
	"context"
	"strconv"
)

// https://sms.ir/rest-api/
var smsir = provider{
	name:            SMSIR,
	url:             "https://api.sms.ir/v1",
	key:             "API_KEY",
	numericSender:   true,
	numericTemplate: true,
	needsSender:     true,
	text: func(ctx context.Context, api api, d Delivery) result {
		return smsirSend(ctx, api, "/send/bulk", map[string]any{
			"lineNumber":  number(api.Sender),
			"messageText": d.Text,
			"mobiles":     []string{d.To},
		})
	},
	template: func(ctx context.Context, api api, d Delivery) result {
		parameters := make([]map[string]string, len(d.Params))
		for i, param := range d.Params {
			parameters[i] = map[string]string{"name": param.Name, "value": param.Value}
		}

		return smsirSend(ctx, api, "/send/verify", map[string]any{
			"mobile":     d.To,
			"templateId": number(d.Template),
			"parameters": parameters,
		})
	},
}

func smsirSend(ctx context.Context, api api, path string, body any) result {
	answer, status, failure := api.header("X-API-KEY", api.Key).json[struct {
		Status  *int   `json:"status"`
		Message scalar `json:"message"`
		Data    struct {
			MessageID  scalar   `json:"messageId"`
			MessageIDs []scalar `json:"messageIds"`
		} `json:"data"`
	}](ctx, path, body)
	if failure != nil {
		return *failure
	}
	if answer.Status == nil {
		return fromStatus(status)
	}

	code := *answer.Status
	reason := answered(string(answer.Message), strconv.Itoa(code))
	switch {
	case code == 104, code == 115:
		return refuse(reason)
	case code == 0, code >= 500:
		return unsure(reason)
	case code != 1:
		return reject(reason)
	}

	id := answer.Data.MessageID
	if len(answer.Data.MessageIDs) > 0 {
		// Each number has its own ID here, and these two say that it has none.
		switch id = answer.Data.MessageIDs[0]; id {
		case "0":
			return refuse("the number is on the blacklist")
		case "":
			return reject("the number is wrong or the message is too long")
		}
	}
	if id == "" || id == "0" {
		return fromStatus(status)
	}

	return sent(string(id))
}
