package payamak

import (
	"cmp"
	"context"
	"net/url"
	"strconv"
)

// https://niksms.com/fa/api-sms
var niksms = provider{
	name:        NikSMS,
	url:         "https://niksms.com",
	key:         "PASSWORD",
	username:    true,
	needsSender: true,
	text: func(ctx context.Context, api api, d Delivery) result {
		answer, status, failure := api.form[struct {
			niksmsAnswer
			// The documentation doesn't say whether the answer is inside Data.
			Data *niksmsAnswer `json:"Data"`
		}](ctx, "/api/v2/send/one", url.Values{
			"username":     {api.Username},
			"password":     {api.Key},
			"message":      {d.Text},
			"senderNumber": {api.Sender},
			"recipient":    {d.To},
			"localId":      {strconv.FormatInt(d.ID, 10)},
		})
		if failure != nil {
			return *failure
		}
		message := answer.niksmsAnswer
		if answer.Data != nil {
			message = *answer.Data
		}
		if message.Status == nil {
			return fromStatus(status)
		}

		code := *message.Status
		description, known := niksmsCodes[code]
		reason := answered(cmp.Or(description, string(message.Warning)), strconv.Itoa(code))
		id := cmp.Or(message.NikID, message.ID)
		switch {
		case code == 1 || code == 13:
			return sent(string(id))
		case code == 11:
			return refuse(reason)
		case code == 2 || !known:
			return unsure(reason)
		default:
			return reject(reason, niksmsFailures[code])
		}
	},
	status: func(ctx context.Context, api api, id string) (DeliveryStatus, *result) {
		codes, _, failure := api.form[[]scalar](ctx, "/fa/publicapi/GetSmsDelivery", url.Values{
			"username": {api.Username},
			"password": {api.Key},
			"nikIds":   {id},
		})
		if failure != nil {
			return "", failure
		}
		if len(codes) == 0 {
			return DeliveryUnknown, nil
		}
		// The documentation doesn't show this answer. Its codes are from
		// https://github.com/sahand12/base-app.
		switch codes[0] {
		case "1", "2", "15", "16", "22":
			return DeliveryPending, nil
		case "3", "18":
			return DeliverySent, nil
		case "21", "23", "24", "25":
			return DeliveryUndelivered, nil
		case "9", "10":
			return DeliveryBlocked, nil
		case "4", "6", "8", "11", "14", "17", "19", "20":
			return DeliveryFailed, nil
		default:
			return DeliveryUnknown, nil
		}
	},
	credit: func(ctx context.Context, api api) (Balance, *result) {
		amount, status, failure := api.form[scalar](ctx, "/fa/publicapi/GetCredit", url.Values{
			"username": {api.Username},
			"password": {api.Key},
		})
		if failure != nil {
			return Balance{}, failure
		}

		return balance(amount, "rial", status)
	},
}

type niksmsAnswer struct {
	ID      scalar `json:"Id"`
	NikID   scalar `json:"NikId"`
	Status  *int   `json:"Status"`
	Warning scalar `json:"WarningMessage"`
}

var niksmsCodes = map[int]string{
	2:  "the provider had an unknown error",
	3:  "the account doesn't have enough credit",
	4:  "messages can't be sent at this hour",
	5:  "the text has a filtered word",
	7:  "the sender line isn't active",
	8:  "a value is missing or wrong",
	9:  "the text is empty",
	10: "the sender line is wrong or belongs to someone else",
	11: "the number is wrong",
	12: "the kind of message is wrong",
	14: "the account is blocked",
	15: "the provider is updating its system",
	18: "the account's time is over",
	19: "the username or the password is wrong",
}

// niksmsFailures are the kinds of failure that NikSMS's codes mean.
var niksmsFailures = map[int]Failure{
	3:  FailureNoCredit,
	15: FailureUnreachable,
	19: FailureInvalidKey,
}
