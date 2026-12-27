package payamak

import (
	"cmp"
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
	status: func(ctx context.Context, api api, id string) (DeliveryStatus, *result) {
		answer, status, failure := api.header("apiKey", api.Key).json[struct {
			msgwayAnswer
			State string `json:"OTPStatus"`
		}](ctx, "/status", map[string]string{"OTPReferenceID": id})
		if failure = answer.failure(status, failure); failure != nil {
			return "", failure
		}
		switch answer.State {
		case "pending":
			return DeliveryPending, nil
		case "sent", "operatorDelivered":
			return DeliverySent, nil
		case "delivered", "seen":
			return DeliveryDelivered, nil
		case "notDelivered":
			return DeliveryUndelivered, nil
		case "failed":
			return DeliveryFailed, nil
		default:
			return DeliveryUnknown, nil
		}
	},
	credit: func(ctx context.Context, api api) (Balance, *result) {
		answer, status, failure := api.header("apiKey", api.Key).form[struct {
			msgwayAnswer
			Data struct {
				Balance scalar `json:"balance"`
			} `json:"data"`
		}](ctx, "/balance/get", nil)
		if failure = answer.failure(status, failure); failure != nil {
			return Balance{}, failure
		}

		return balance(answer.Data.Balance, "", status)
	},
}

type msgwayAnswer struct {
	Status string `json:"status"`
	Error  *struct {
		Code    scalar `json:"code"`
		Message scalar `json:"message"`
	} `json:"error"`
}

// failure is why a question has no answer.
func (a msgwayAnswer) failure(status int, failure *result) *result {
	switch {
	case failure != nil:
		return failure
	case a.Status == "success":
		return nil
	case a.Status != "error" || a.Error == nil:
		return unreadable(status)
	}

	code, _ := strconv.Atoi(string(a.Error.Code))

	return failed(answered(string(a.Error.Message), cmp.Or(string(a.Error.Code), strconv.Itoa(status))), msgwayFailure(code, status))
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
		msgwayAnswer
		ReferenceID scalar `json:"referenceID"`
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

	return reject(reason, msgwayFailure(code, status))
}

// msgwayFailure is the kind of failure that a code means, or else the status.
func msgwayFailure(code, status int) Failure {
	if code == 12 {
		return FailureTemplateMissing
	}

	return cmp.Or(httpFailures[code], httpFailures[status])
}
