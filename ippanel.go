package payamak

import (
	"context"
	"net/url"
	"strconv"
	"time"
)

// https://ippanelcom.github.io/Edge-Document/
var ippanel = provider{
	name:                IPPanel,
	url:                 "https://edge.ippanel.com/v1",
	key:                 "API_KEY",
	needsSender:         true,
	templatesNeedSender: true,
	text: func(ctx context.Context, api api, d Delivery) result {
		body := map[string]any{
			"sending_type": "webservice",
			"from_number":  api.Sender,
			"message":      d.Text,
			"params":       map[string]any{"recipients": []string{"+98" + d.To[1:]}},
		}
		if !d.At.IsZero() {
			body["send_time"] = d.At.UTC().Format(time.DateTime)
		}

		return ippanelSend(ctx, api, body)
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
	schedules: true,
	status: func(ctx context.Context, api api, id string) (DeliveryStatus, *result) {
		recipients, _, failure := ippanelRead(api.header("Authorization", api.Key).get[ippanelAnswer[[]struct {
			Status scalar `json:"message_status"`
		}]](ctx, "/api/report/recipients?"+url.Values{"bulk_id": {id}}.Encode()))
		if failure != nil {
			return "", failure
		}
		if len(recipients) == 0 {
			return DeliveryUnknown, nil
		}
		switch recipients[0].Status {
		case "":
			return DeliveryPending, nil
		case "0", "1":
			return DeliverySent, nil
		case "2":
			return DeliveryDelivered, nil
		case "3":
			return DeliveryUndelivered, nil
		case "4":
			return DeliveryBlocked, nil
		default:
			return DeliveryUnknown, nil
		}
	},
	credit: func(ctx context.Context, api api) (Balance, *result) {
		account, status, failure := ippanelRead(api.header("Authorization", api.Key).get[ippanelAnswer[struct {
			Credit scalar `json:"credit"`
		}]](ctx, "/api/payment/credit/mine"))
		if failure != nil {
			return Balance{}, failure
		}

		return balance(account.Credit, "", status)
	},
	received: func(ctx context.Context, api api) ([]ReceivedMessage, *result) {
		list, _, failure := ippanelRead(api.header("Authorization", api.Key).json[ippanelAnswer[[]struct {
			ID   scalar `json:"messages_inbox_id"`
			From scalar `json:"from"`
			To   scalar `json:"number"`
			Text scalar `json:"message"`
			At   scalar `json:"time"`
		}]](ctx, "/api/report/messages-inbox", map[string]any{"page": 1, "per_page": 100}))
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
		return ippanelSend(ctx, api, map[string]any{
			"sending_type": "votp",
			"message":      d.Text,
			"params":       map[string]any{"recipients": []string{"+98" + d.To[1:]}},
		})
	},
}

type ippanelAnswer[T any] struct {
	Data T `json:"data"`
	Meta *struct {
		Status  *bool  `json:"status"`
		Message scalar `json:"message"`
	} `json:"meta"`
}

// ippanelRead returns the data of the answer to a question.
func ippanelRead[T any](answer ippanelAnswer[T], status int, failure *result) (T, int, *result) {
	switch {
	case failure != nil:
	case answer.Meta == nil || answer.Meta.Status == nil:
		failure = unreadable(status)
	case !*answer.Meta.Status:
		failure = failed(answered(string(answer.Meta.Message), strconv.Itoa(status)), httpFailures[status])
	}

	return answer.Data, status, failure
}

func ippanelSend(ctx context.Context, api api, body any) result {
	answer, status, failure := api.header("Authorization", api.Key).json[ippanelAnswer[struct {
		IDs []scalar `json:"message_outbox_ids"`
	}]](ctx, "/api/send", body)
	if failure != nil {
		return *failure
	}

	switch {
	case answer.Meta == nil || answer.Meta.Status == nil:
		return fromStatus(status)
	case !*answer.Meta.Status && status < 500:
		return reject(answered(string(answer.Meta.Message), strconv.Itoa(status)), httpFailures[status])
	case !*answer.Meta.Status:
		return unsure(answered(string(answer.Meta.Message), strconv.Itoa(status)))
	case len(answer.Data.IDs) == 0 || answer.Data.IDs[0] == "":
		return fromStatus(status)
	default:
		return sent(string(answer.Data.IDs[0]))
	}
}
