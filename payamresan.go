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
	text:          first(payamresanTexts),
	many:          payamresanTexts,
	// The provider's examples give this limit for its version 3, and none for this one.
	atOnce: 99,
	template: func(ctx context.Context, api api, d Delivery) result {
		recipient := payamresanRecipient(d)
		recipient["parameters"] = values(d)

		return payamresanSend(ctx, api, []Delivery{d}, "/SendTokenMulti", map[string]any{
			"apiKey":      api.Key,
			"templateKey": d.Template,
			"recipients":  []map[string]any{recipient},
		})[0]
	},
	callsReadCodes: true,
	// https://github.com/Mojeshahr/go-sms-webservice has this one, and the page doesn't.
	call: func(ctx context.Context, api api, d Delivery) result {
		body := payamresanRecipient(d)
		body["apiKey"] = api.Key
		body["code"] = d.Text
		body["repeat"] = false

		return payamresanSend(ctx, api, []Delivery{d}, "/SendVoiceOtp", body)[0]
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
	TraceID    scalar `json:"userTraceId"`
	StatusCode *int   `json:"statusCode"`
	Status     scalar `json:"status"`
}

// payamresanAsk asks a question and returns its answer's result.
func payamresanAsk[T any](ctx context.Context, api api, path string, body any) (T, int, *result) {
	answer, status, failure := api.json[payamresanAnswer[T]](ctx, path, body)
	switch {
	case failure != nil:
	case !answer.Success && answer.ErrorCode != nil:
		failure = failed(answered(string(answer.Error), strconv.Itoa(*answer.ErrorCode)), payamresanFailures[*answer.ErrorCode])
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

func payamresanTexts(ctx context.Context, api api, ds []Delivery) []result {
	var at any
	if !ds[0].At.IsZero() {
		at = ds[0].At.In(tehran).Format("2006-01-02T15:04:05")
	}
	recipients := make([]map[string]any, len(ds))
	for i, d := range ds {
		recipients[i] = payamresanRecipient(d)
	}

	return payamresanSend(ctx, api, ds, "/Send", map[string]any{
		"apiKey":     api.Key,
		"sender":     number(api.Sender),
		"text":       ds[0].Text,
		"recipients": recipients,
		"sendTime":   at,
	})
}

func payamresanSend(ctx context.Context, api api, ds []Delivery, path string, body any) []result {
	answer, status, failure := api.json[payamresanAnswer[[]payamresanMessage]](ctx, path, body)
	if failure != nil {
		return forAll(ds, *failure)
	}
	if answer.Success {
		results := make([]result, len(ds))
		for i, d := range ds {
			results[i] = fromStatus(status)
			message := entryOf(ds, d, answer.Result, func(message payamresanMessage) bool {
				return string(message.TraceID) == strconv.FormatInt(d.ID, 10)
			})
			if message != nil && message.ID != "" {
				results[i] = sent(string(message.ID))
			}
		}

		return results
	}
	if answer.ErrorCode == nil {
		return forAll(ds, fromStatus(status))
	}

	code := *answer.ErrorCode
	reason := answered(string(answer.Error), strconv.Itoa(code))
	switch code {
	case 13:
		return forAll(ds, refuse(reason))
	case 0, 100:
		return forAll(ds, unsure(reason))
	default:
		return forAll(ds, reject(reason, payamresanFailures[code]))
	}
}

// payamresanFailures are the kinds of failure that Payam Resan's codes mean.
var payamresanFailures = map[int]Failure{
	1:  FailureInvalidKey,
	11: FailureInvalidKey,
	19: FailureNoCredit,
	15: FailureRateLimited,
	16: FailureRateLimited,
	17: FailureRateLimited,
	18: FailureRateLimited,
	20: FailureRateLimited,
	21: FailureRateLimited,
	22: FailureRateLimited,
	24: FailureRateLimited,
}
