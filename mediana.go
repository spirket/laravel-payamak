package payamak

import (
	"cmp"
	"context"
	"net/http"
	"net/url"
	"strconv"
)

// https://apidoc.mediana.ir/
var mediana = provider{
	name: Mediana,
	url:  "https://api.mediana.ir",
	key:  "API_KEY",
	text: func(ctx context.Context, api api, d Delivery) result {
		return medianaSend(ctx, api, "/sms/v1/send/sms", medianaLine(api, map[string]any{
			"recipients":  []string{d.To},
			"messageText": d.Text,
		}))
	},
	template: func(ctx context.Context, api api, d Delivery) result {
		return medianaSend(ctx, api, "/sms/v1/send/pattern", medianaLine(api, map[string]any{
			"recipients":  []string{d.To},
			"patternCode": d.Template,
			"parameters":  named(d),
		}))
	},
	status: func(ctx context.Context, api api, id string) (DeliveryStatus, *result) {
		request, _, failure := medianaAsk[struct {
			Status string `json:"status"`
			Items  []struct {
				Status string `json:"status"`
			} `json:"smsItems"`
		}](ctx, api, "/sms/v1/send-requests/status/"+url.PathEscape(id))
		if failure != nil {
			return "", failure
		}
		state := request.Status
		if len(request.Items) > 0 {
			state = request.Items[0].Status
		}
		switch state {
		case "PendingApproval":
			return DeliveryPending, nil
		case "SendToOperator":
			return DeliverySent, nil
		case "Delivered":
			return DeliveryDelivered, nil
		case "Undelivered":
			return DeliveryUndelivered, nil
		case "MessageBlackListed":
			return DeliveryBlocked, nil
		case "Failed", "Canceled":
			return DeliveryFailed, nil
		default:
			return DeliveryUnknown, nil
		}
	},
	credit: func(ctx context.Context, api api) (Balance, *result) {
		account, status, failure := medianaAsk[struct {
			Balance scalar `json:"balance"`
		}](ctx, api, "/sms/v1/account/balance")
		if failure != nil {
			return Balance{}, failure
		}

		return balance(account.Balance, "", status)
	},
	received: func(ctx context.Context, api api) ([]ReceivedMessage, *result) {
		list, _, failure := medianaAsk[[]struct {
			ID   scalar `json:"receiveId"`
			From scalar `json:"sourceAddress"`
			To   scalar `json:"destinationAddress"`
			Text scalar `json:"messageText"`
			At   scalar `json:"receiveDateTime"`
		}](ctx, api, "/sms/v1/send-requests/inbox?skip=0&take=100&sort=ReceiveDateTime%3Adesc")
		if failure != nil {
			return nil, failure
		}
		messages := make([]ReceivedMessage, len(list))
		for i, message := range list {
			messages[i] = received(message.ID, message.From, message.To, message.Text, message.At)
		}

		return messages, nil
	},
	callsReadCodes: true,
	call: func(ctx context.Context, api api, d Delivery) result {
		return medianaSend(ctx, api, "/Voip/v1/send/otp", map[string]any{"recipient": d.To, "otp": d.Text})
	},
}

// medianaLine adds the line. Without one, Mediana chooses it for this type of message.
func medianaLine(api api, body map[string]any) map[string]any {
	if api.Sender == "" {
		body["type"] = "Informational"
	} else {
		body["sendingNumber"] = api.Sender
	}

	return body
}

func medianaSend(ctx context.Context, api api, path string, body map[string]any) result {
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
			return reject(reason, cmp.Or(httpFailures[code], httpFailures[status]))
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

// medianaAsk asks a question and returns its answer's data.
func medianaAsk[T any](ctx context.Context, api api, path string) (T, int, *result) {
	answer, status, failure := api.header("X-API-KEY", api.Key).get[struct {
		Meta *struct {
			Message scalar `json:"errorMessage"`
		} `json:"meta"`
		Data T `json:"data"`
	}](ctx, path)
	switch {
	case failure != nil:
	case answer.Meta == nil:
		failure = unreadable(status)
	case status >= http.StatusMultipleChoices:
		failure = failed(answered(string(answer.Meta.Message), strconv.Itoa(status)), httpFailures[status])
	}

	return answer.Data, status, failure
}
