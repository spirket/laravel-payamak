package payamak

import (
	"cmp"
	"context"
	"net/http"
	"strconv"
)

// https://apidoc.mediana.ir/
var mediana = provider{
	name: Mediana,
	url:  "https://api.mediana.ir",
	key:  "API_KEY",
	text: func(ctx context.Context, api api, d Delivery) result {
		return medianaSend(ctx, api, "/sms/v1/send/sms", map[string]any{
			"recipients":  []string{d.To},
			"messageText": d.Text,
		})
	},
	template: func(ctx context.Context, api api, d Delivery) result {
		return medianaSend(ctx, api, "/sms/v1/send/pattern", map[string]any{
			"recipients":  []string{d.To},
			"patternCode": d.Template,
			"parameters":  named(d),
		})
	},
}

func medianaSend(ctx context.Context, api api, path string, body map[string]any) result {
	// Without a line, Mediana chooses one for this type of message.
	if api.Sender == "" {
		body["type"] = "Informational"
	} else {
		body["sendingNumber"] = api.Sender
	}
	answer, status, failure := api.header("X-API-KEY", api.Key).json[struct {
		Meta *struct {
			Message scalar `json:"errorMessage"`
			Errors  []struct {
				Code int `json:"errorCode"`
			} `json:"errors"`
		} `json:"meta"`
		Data *struct {
			Succeed   *bool  `json:"succeed"`
			RequestID scalar `json:"requestId"`
			Message   scalar `json:"message"`
			Items     []struct {
				InBlackList bool `json:"isInBlackList"`
			} `json:"smsItems"`
		} `json:"data"`
	}](ctx, path, body)
	if failure != nil {
		return *failure
	}
	if answer.Meta == nil {
		return fromStatus(status)
	}

	if status >= http.StatusMultipleChoices {
		code := status
		if len(answer.Meta.Errors) > 0 {
			code = cmp.Or(answer.Meta.Errors[0].Code, status)
		}
		reason := answered(string(answer.Meta.Message), strconv.Itoa(code))
		switch {
		case code == 1041, code == 1047:
			return refuse(reason)
		case code == 1021, status >= http.StatusInternalServerError:
			return unsure(reason)
		default:
			return reject(reason)
		}
	}

	switch {
	case answer.Data == nil:
		return fromStatus(status)
	case answer.Data.Succeed != nil && !*answer.Data.Succeed:
		return reject(answered(string(answer.Data.Message), strconv.Itoa(status)))
	case answer.Data.RequestID == "":
		return fromStatus(status)
	case len(answer.Data.Items) > 0 && answer.Data.Items[0].InBlackList:
		return refuse("the number is on the blacklist")
	default:
		return sent(string(answer.Data.RequestID))
	}
}
