package payamak

import (
	"context"
	"net/url"
	"strconv"
)

// https://docs.farazsms.com/
var farazsms = provider{
	name:                FarazSMS,
	url:                 "https://api.iranpayamak.com/ws/v1",
	key:                 "API_KEY",
	needsSender:         true,
	templatesNeedSender: true,
	text:                farazsmsSend,
	template:            farazsmsSend,
	callsReadCodes:      true,
	call:                farazsmsSend,
	// The same Idempotency-Key gets the first answer again, not a new message.
	confirm: func(ctx context.Context, api api, d Delivery) result { return repeated(farazsmsSend(ctx, api, d)) },
	status: func(ctx context.Context, api api, id string) (DeliveryStatus, *result) {
		items, _, failure := farazsmsAsk[farazsmsPage[struct {
			Status string `json:"status"`
		}]](ctx, api, "/send_request/"+url.PathEscape(id)+"/items")
		if failure != nil {
			return "", failure
		}
		if len(items.Data) == 0 {
			return DeliveryUnknown, nil
		}
		switch items.Data[0].Status {
		case "not-started", "in-queue":
			return DeliveryPending, nil
		case "sent":
			return DeliverySent, nil
		case "delivered":
			return DeliveryDelivered, nil
		case "delivery-failure":
			return DeliveryUndelivered, nil
		case "blacklist":
			return DeliveryBlocked, nil
		case "send-failure", "system-error":
			return DeliveryFailed, nil
		default:
			return DeliveryUnknown, nil
		}
	},
	credit: func(ctx context.Context, api api) (Balance, *result) {
		account, status, failure := farazsmsAsk[struct {
			Amount scalar `json:"balanceAmount"`
		}](ctx, api, "/account/balance")
		if failure != nil {
			return Balance{}, failure
		}

		return balance(account.Amount, "toman", status)
	},
	received: func(ctx context.Context, api api) ([]ReceivedMessage, *result) {
		list, _, failure := farazsmsAsk[farazsmsPage[struct {
			From scalar `json:"from"`
			To   scalar `json:"to"`
			Text scalar `json:"text"`
			// The provider writes it this way.
			At scalar `json:"recievedAt"`
		}]](ctx, api, "/inbox?limit=100")
		if failure != nil {
			return nil, failure
		}
		messages := make([]ReceivedMessage, len(list.Data))
		for i, message := range list.Data {
			messages[i] = received("", message.From, message.To, message.Text, message.At)
		}

		return messages, nil
	},
}

func farazsmsSend(ctx context.Context, api api, d Delivery) result {
	path, body := "/sms/simple", map[string]any{
		"text":          d.Text,
		"recipients":    []string{d.To},
		"line_number":   api.Sender,
		"number_format": "english",
	}
	switch {
	case d.Voice:
		path, body = "/voice-otp/send", map[string]any{"recipient": d.To, "code": d.Text}
	case d.Template != "":
		path, body = "/sms/pattern", map[string]any{
			"code":          d.Template,
			"attributes":    named(d),
			"recipient":     d.To,
			"line_number":   api.Sender,
			"number_format": "english",
		}
	}

	key := "payamak-" + strconv.FormatInt(d.ID, 10)
	answer, status, failure := api.header("Api-Key", api.Key).header("Idempotency-Key", key).json[struct {
		Status  string `json:"status"`
		Message scalar `json:"message"`
		Data    *struct {
			ID     scalar `json:"id"`
			Status string `json:"status"`
		} `json:"data"`
	}](ctx, path, body)
	if failure != nil {
		return *failure
	}

	switch {
	case status >= 300 || answer.Status == "error":
		failure := fromStatus(status)
		if status < 300 {
			failure = reject(failure.reason)
		}
		if answer.Message != "" {
			failure.reason = answered(string(answer.Message), strconv.Itoa(status))
		}

		return failure
	case answer.Status != "success" || answer.Data == nil || answer.Data.ID == "":
		return fromStatus(status)
	}
	switch answer.Data.Status {
	case "insufficient-balance":
		return reject("the message's status is "+answer.Data.Status, FailureNoCredit)
	case "rejected", "cancelled", "canceled":
		return reject("the message's status is " + answer.Data.Status)
	default:
		return sent(string(answer.Data.ID))
	}
}

type farazsmsPage[T any] struct {
	Data []T `json:"data"`
}

// farazsmsAsk asks a question and returns its answer's data.
func farazsmsAsk[T any](ctx context.Context, api api, path string) (T, int, *result) {
	answer, status, failure := api.header("Api-Key", api.Key).get[struct {
		Status  string `json:"status"`
		Message scalar `json:"message"`
		Data    T      `json:"data"`
	}](ctx, path)
	switch {
	case failure != nil:
	case answer.Status == "success" && status < 300:
	case answer.Message != "":
		failure = failed(answered(string(answer.Message), strconv.Itoa(status)), httpFailures[status])
	default:
		failure = unreadable(status)
	}

	return answer.Data, status, failure
}
