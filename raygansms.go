package payamak

import (
	"context"
	"strconv"
)

// https://raygansms.com/Upload/RestFulSmsWebservice.pdf
var raygansms = provider{
	name:        RayganSMS,
	url:         "https://www.raygansms.com/api/smsAPI",
	key:         "PASSWORD",
	username:    true,
	needsSender: true,
	text: func(ctx context.Context, api api, d Delivery) result {
		// A time in the past sends the message now.
		at := int64(0)
		if !d.At.IsZero() {
			at = d.At.Unix()
		}
		answer, status, failure := api.basicAuth().json[raygansmsAnswer[scalar]](ctx, "/SendMessage", map[string]any{
			"PhoneNumber":         api.Sender,
			"Message":             d.Text,
			"Mobiles":             []string{d.To},
			"UserGroupID":         strconv.FormatInt(d.ID, 10),
			"SendDateInTimeStamp": at,
		})
		if failure != nil {
			return *failure
		}
		if answer.Code == nil {
			return fromStatus(status)
		}

		code := *answer.Code
		reason := answered(string(answer.Message), strconv.Itoa(code))
		switch {
		case code == 0 && answer.Result != "":
			return sent(string(answer.Result))
		case code == 3003:
			return reject(reason, FailureNoCredit)
		case code >= 1001 && code <= 2009, code == 3004:
			return reject(reason)
		default:
			return unsure(reason)
		}
	},
	schedules: true,
	status: func(ctx context.Context, api api, id string) (DeliveryStatus, *result) {
		groups, _, failure := raygansmsAsk[[]struct {
			Status   int `json:"StatusCode"`
			Messages []struct {
				Status scalar `json:"Status"`
			} `json:"ReceivedMsgs"`
		}](ctx, api, "/GroupMessageStatus", map[string]any{"GroupMessageId": id})
		if failure != nil {
			return "", failure
		}
		if len(groups) == 0 {
			return DeliveryUnknown, nil
		}
		switch groups[0].Status {
		case 2:
			return DeliveryPending, nil
		case 3:
			return DeliveryFailed, nil
		}
		if len(groups[0].Messages) == 0 {
			return DeliveryUnknown, nil
		}
		switch groups[0].Messages[0].Status {
		case "1":
			return DeliveryDelivered, nil
		case "2":
			return DeliveryUndelivered, nil
		case "8":
			return DeliverySent, nil
		case "16", "23", "27":
			return DeliveryFailed, nil
		case "x":
			return DeliveryPending, nil
		default:
			return DeliveryUnknown, nil
		}
	},
	credit: func(ctx context.Context, api api) (Balance, *result) {
		amount, status, failure := raygansmsAsk[scalar](ctx, api, "/GetCredit", map[string]any{})
		if failure != nil {
			return Balance{}, failure
		}

		return balance(amount, "", status)
	},
}

type raygansmsAnswer[T any] struct {
	Code    *int   `json:"Code"`
	Message scalar `json:"Message"`
	Result  T      `json:"Result"`
}

// raygansmsAsk asks a question and returns its answer's result.
func raygansmsAsk[T any](ctx context.Context, api api, path string, body any) (T, int, *result) {
	answer, status, failure := api.basicAuth().json[raygansmsAnswer[T]](ctx, path, body)
	switch {
	case failure != nil:
	case answer.Code == nil:
		failure = unreadable(status)
	case *answer.Code != 0:
		failure = failed(answered(string(answer.Message), strconv.Itoa(*answer.Code)))
		if *answer.Code == 3003 {
			failure.failure = FailureNoCredit
		}
	}

	return answer.Result, status, failure
}
