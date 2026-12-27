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
	text:            first(smsirTexts),
	many:            smsirTexts,
	atOnce:          100,
	template: func(ctx context.Context, api api, d Delivery) result {
		parameters := make([]map[string]string, len(d.Params))
		for i, param := range d.Params {
			parameters[i] = map[string]string{"name": param.Name, "value": param.Value}
		}

		return smsirSend(ctx, api, []Delivery{d}, "/send/verify", map[string]any{
			"mobile":     d.To,
			"templateId": number(d.Template),
			"parameters": parameters,
		})[0]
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

func smsirTexts(ctx context.Context, api api, ds []Delivery) []result {
	numbers := make([]string, len(ds))
	for i, d := range ds {
		numbers[i] = d.To
	}
	body := map[string]any{"lineNumber": number(api.Sender), "messageText": ds[0].Text, "mobiles": numbers}
	if !ds[0].At.IsZero() {
		body["sendDateTime"] = ds[0].At.Unix()
	}

	return smsirSend(ctx, api, ds, "/send/bulk", body)
}

func smsirSend(ctx context.Context, api api, ds []Delivery, path string, body any) []result {
	answer, status, failure := api.header("X-API-KEY", api.Key).json[struct {
		Status  *int   `json:"status"`
		Message scalar `json:"message"`
		Data    struct {
			MessageID  scalar   `json:"messageId"`
			MessageIDs []scalar `json:"messageIds"`
		} `json:"data"`
	}](ctx, path, body)
	if failure != nil {
		return forAll(ds, *failure)
	}
	if answer.Status == nil {
		return forAll(ds, fromStatus(status))
	}

	code := *answer.Status
	reason := answered(string(answer.Message), strconv.Itoa(code))
	switch {
	case code == 104, code == 115:
		return forAll(ds, refuse(reason))
	case code == 0, code >= 500:
		return forAll(ds, unsure(reason))
	case code != 1:
		return forAll(ds, reject(reason, smsirFailures[code]))
	}

	ids := answer.Data.MessageIDs
	if len(ids) == 0 && answer.Data.MessageID != "" && answer.Data.MessageID != "0" {
		return forAll(ds, sent(string(answer.Data.MessageID)))
	}
	// The IDs are in the order of the numbers, so a list of another length can't be read.
	if len(ids) == 0 || len(ids) != len(ds) && len(ds) > 1 {
		return forAll(ds, fromStatus(status))
	}
	results := make([]result, len(ds))
	for i := range ds {
		switch ids[i] {
		case "0":
			results[i] = refuse("the number is on the blacklist")
		case "":
			results[i] = reject("the number is wrong or the message is too long")
		default:
			results[i] = sent(string(ids[i]))
		}
	}

	return results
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
		failure = failed(answered(string(answer.Message), strconv.Itoa(*answer.Status)), smsirFailures[*answer.Status])
	}

	return answer.Data, status, failure
}

// smsirFailures are the kinds of failure that SMS.ir's codes mean.
var smsirFailures = map[int]Failure{
	10:  FailureInvalidKey,
	11:  FailureInvalidKey,
	20:  FailureRateLimited,
	102: FailureNoCredit,
	113: FailureTemplateMissing,
}
