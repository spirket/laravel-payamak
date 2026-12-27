package payamak

import (
	"context"
	"strconv"
)

// https://payam-resan.com/web-service/
var payamresan = provider{
	name:          PayamResan,
	url:           "https://www.payam-resan.com/uapi/v4",
	key:           "API_KEY",
	numericSender: true,
	needsSender:   true,
	positional:    true,
	text: func(ctx context.Context, api api, d Delivery) result {
		return payamresanSend(ctx, api, "/Send", map[string]any{
			"apiKey":     api.Key,
			"sender":     number(api.Sender),
			"text":       d.Text,
			"recipients": []map[string]any{payamresanRecipient(d)},
			"sendTime":   nil,
		})
	},
	template: func(ctx context.Context, api api, d Delivery) result {
		recipient := payamresanRecipient(d)
		recipient["parameters"] = values(d)

		return payamresanSend(ctx, api, "/SendTokenMulti", map[string]any{
			"apiKey":      api.Key,
			"templateKey": d.Template,
			"recipients":  []map[string]any{recipient},
		})
	},
	callsReadCodes: true,
	// https://github.com/Mojeshahr/go-sms-webservice has this one, and the page doesn't.
	call: func(ctx context.Context, api api, d Delivery) result {
		body := payamresanRecipient(d)
		body["apiKey"] = api.Key
		body["code"] = d.Text
		body["repeat"] = false

		return payamresanSend(ctx, api, "/SendVoiceOtp", body)
	},
	confirm: func(ctx context.Context, api api, d Delivery) result {
		answer, _, failure := api.json[payamresanAnswer](ctx, "/StatusByUserTraceId", map[string]any{
			"apiKey":       api.Key,
			"userTraceIds": []string{strconv.FormatInt(d.ID, 10)},
		})
		if failure != nil || !answer.Success || len(answer.Result) == 0 || answer.Result[0].StatusCode == nil {
			return unsure("")
		}

		message := answer.Result[0]
		code := *message.StatusCode
		switch {
		case code == 8:
			return reject("the provider didn't get the message")
		case code == 7, code == 12:
			return refuse(answered(string(message.Status), strconv.Itoa(code)))
		case code == 10, message.ID == "":
			return unsure("")
		default:
			return sent(string(message.ID))
		}
	},
}

type payamresanAnswer struct {
	Success   bool   `json:"success"`
	ErrorCode *int   `json:"errorCode"`
	Error     scalar `json:"error"`
	Result    []struct {
		ID         scalar `json:"id"`
		StatusCode *int   `json:"statusCode"`
		Status     scalar `json:"status"`
	} `json:"result"`
}

func payamresanRecipient(d Delivery) map[string]any {
	return map[string]any{
		"destination": number("98" + d.To[1:]),
		"userTraceId": strconv.FormatInt(d.ID, 10),
	}
}

func payamresanSend(ctx context.Context, api api, path string, body any) result {
	answer, status, failure := api.json[payamresanAnswer](ctx, path, body)
	if failure != nil {
		return *failure
	}
	if answer.Success && len(answer.Result) > 0 && answer.Result[0].ID != "" {
		return sent(string(answer.Result[0].ID))
	}
	if answer.Success || answer.ErrorCode == nil {
		return fromStatus(status)
	}

	code := *answer.ErrorCode
	reason := answered(string(answer.Error), strconv.Itoa(code))
	switch code {
	case 13:
		return refuse(reason)
	case 0, 100:
		return unsure(reason)
	default:
		return reject(reason)
	}
}
