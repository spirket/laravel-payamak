package payamak

import (
	"context"
	"net/http"
	"strconv"
)

// https://msgway.com/doc
var msgway = provider{
	name:               MsgWay,
	url:                "https://api.msgway.com",
	key:                "API_KEY",
	numericTemplate:    true,
	positional:         true,
	callsWithTemplates: true,
	template: func(ctx context.Context, api api, d Delivery) result {
		return msgwaySend(ctx, api, "sms", d)
	},
	call: func(ctx context.Context, api api, d Delivery) result {
		return msgwaySend(ctx, api, "ivr", d)
	},
}

func msgwaySend(ctx context.Context, api api, method string, d Delivery) result {
	body := map[string]any{
		"mobile":     "+98" + d.To[1:],
		"method":     method,
		"templateID": number(d.Template),
	}
	// A login code has its own field. The other values go by their order.
	var params []string
	for _, param := range d.Params {
		if param.Name == "code" {
			body["code"] = param.Value
		} else {
			params = append(params, param.Value)
		}
	}
	if params != nil {
		body["params"] = params
	}

	answer, status, failure := api.header("apiKey", api.Key).json[struct {
		Status      string `json:"status"`
		ReferenceID scalar `json:"referenceID"`
		Error       *struct {
			Code    scalar `json:"code"`
			Message scalar `json:"message"`
		} `json:"error"`
	}](ctx, "/send", body)
	if failure != nil {
		return *failure
	}

	switch {
	case answer.Status == "success" && answer.ReferenceID != "":
		return sent(string(answer.ReferenceID))
	case answer.Status != "error" || answer.Error == nil:
		return fromStatus(status)
	}
	code, err := strconv.Atoi(string(answer.Error.Code))
	if err != nil {
		code = status
	}
	reason := answered(string(answer.Error.Message), strconv.Itoa(code))
	if status >= http.StatusInternalServerError {
		return unsure(reason)
	}

	return reject(reason)
}
