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
		var at any
		if !d.At.IsZero() {
			at = d.At.In(tehran).Format("2006-01-02T15:04:05")
		}

		return payamresanSend(ctx, api, "/Send", map[string]any{
			"apiKey":     api.Key,
			"sender":     number(api.Sender),
			"text":       d.Text,
			"recipients": []map[string]any{payamresanRecipient(d)},
			"sendTime":   at,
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
		answer, _, failure := api.json[payamresanAnswer[[]payamresanMessage]](ctx, "/StatusByUserTraceId", map[string]any{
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
	schedules: true,
	status: func(ctx context.Context, api api, id string) (DeliveryStatus, *result) {
		messages, _, failure := payamresanAsk[[]payamresanMessage](ctx, api, "/StatusById", map[string]any{
			"apiKey": api.Key,
			"ids":    []string{id},
		})
		if failure != nil {
			return "", failure
		}
		if len(messages) == 0 || messages[0].StatusCode == nil {
			return DeliveryUnknown, nil
		}
		switch *messages[0].StatusCode {
		case 0, 2:
			return DeliveryPending, nil
		case 1, 3:
			return DeliverySent, nil
		case 4:
			return DeliveryDelivered, nil
		case 5, 9, 11:
			return DeliveryUndelivered, nil
		case 7, 12, 15, 16:
			return DeliveryBlocked, nil
		case 6, 13, 14, 17:
			return DeliveryFailed, nil
		default:
			return DeliveryUnknown, nil
		}
	},
	credit: func(ctx context.Context, api api) (Balance, *result) {
		account, status, failure := payamresanAsk[struct {
			Credit scalar `json:"credit"`
		}](ctx, api, "/GetAccountInfo", map[string]any{"apiKey": api.Key})
		if failure != nil {
			return Balance{}, failure
		}

		return balance(account.Credit, "rial", status)
	},
	received: func(ctx context.Context, api api) ([]ReceivedMessage, *result) {
		list, _, failure := payamresanAsk[[]struct {
			ID   scalar `json:"id"`
			Text scalar `json:"text"`
			From scalar `json:"from"`
			To   scalar `json:"to"`
			At   scalar `json:"time"`
		}](ctx, api, "/GetInbox", map[string]any{"apiKey": api.Key})
		if failure != nil {
			return nil, failure
		}
		messages := make([]ReceivedMessage, len(list))
		for i, message := range list {
			messages[i] = received(message.ID, message.From, message.To, message.Text, message.At)
		}

		return messages, nil
	},
}

type payamresanAnswer[T any] struct {
	Success   bool   `json:"success"`
	ErrorCode *int   `json:"errorCode"`
	Error     scalar `json:"error"`
	Result    T      `json:"result"`
}

type payamresanMessage struct {
	ID         scalar `json:"id"`
	StatusCode *int   `json:"statusCode"`
	Status     scalar `json:"status"`
}

// payamresanAsk asks a question and returns its answer's result.
func payamresanAsk[T any](ctx context.Context, api api, path string, body any) (T, int, *result) {
	answer, status, failure := api.json[payamresanAnswer[T]](ctx, path, body)
	switch {
	case failure != nil:
	case !answer.Success && answer.ErrorCode != nil:
		failure = failed(answered(string(answer.Error), strconv.Itoa(*answer.ErrorCode)))
	case !answer.Success:
		failure = unreadable(status)
	}

	return answer.Result, status, failure
}

func payamresanRecipient(d Delivery) map[string]any {
	return map[string]any{
		"destination": number("98" + d.To[1:]),
		"userTraceId": strconv.FormatInt(d.ID, 10),
	}
}

func payamresanSend(ctx context.Context, api api, path string, body any) result {
	answer, status, failure := api.json[payamresanAnswer[[]payamresanMessage]](ctx, path, body)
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
