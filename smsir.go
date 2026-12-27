package payamak

import (
	"context"
	"net/url"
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
		body := map[string]any{
			"lineNumber":  number(api.Sender),
			"messageText": d.Text,
			"mobiles":     []string{d.To},
		}
		if !d.At.IsZero() {
			body["sendDateTime"] = d.At.Unix()
		}

		return smsirSend(ctx, api, "/send/bulk", body)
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
	schedules: true,
	status: func(ctx context.Context, api api, id string) (DeliveryStatus, *result) {
		message, _, failure := smsirAsk[struct {
			State *int `json:"deliveryState"`
		}](ctx, api, "/send/"+url.PathEscape(id))
		if failure != nil {
			return "", failure
		}
		if message.State == nil {
			return DeliveryPending, nil
		}
		switch *message.State {
		case 1:
			return DeliveryDelivered, nil
		case 2:
			return DeliveryUndelivered, nil
		case 3, 5:
			return DeliverySent, nil
		case 4, 6:
			return DeliveryFailed, nil
		case 7:
			return DeliveryBlocked, nil
		default:
			return DeliveryUnknown, nil
		}
	},
	credit: func(ctx context.Context, api api) (Balance, *result) {
		amount, status, failure := smsirAsk[scalar](ctx, api, "/credit")
		if failure != nil {
			return Balance{}, failure
		}

		return balance(amount, "", status)
	},
	received: func(ctx context.Context, api api) ([]ReceivedMessage, *result) {
		list, _, failure := smsirAsk[[]struct {
			Text scalar `json:"messageText"`
			Line scalar `json:"number"`
			From scalar `json:"mobile"`
			At   scalar `json:"receivedDateTime"`
		}](ctx, api, "/receive/latest?count=100")
		if failure != nil {
			return nil, failure
		}
		messages := make([]ReceivedMessage, len(list))
		for i, message := range list {
			messages[i] = received("", message.From, message.Line, message.Text, message.At)
		}

		return messages, nil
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

// smsirAsk asks a question and returns its answer's data.
func smsirAsk[T any](ctx context.Context, api api, path string) (T, int, *result) {
	answer, status, failure := api.header("X-API-KEY", api.Key).get[struct {
		Status  *int   `json:"status"`
		Message scalar `json:"message"`
		Data    T      `json:"data"`
	}](ctx, path)
	switch {
	case failure != nil:
	case answer.Status == nil:
		failure = unreadable(status)
	case *answer.Status != 1:
		failure = failed(answered(string(answer.Message), strconv.Itoa(*answer.Status)))
	}

	return answer.Data, status, failure
}
