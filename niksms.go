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
	url:         "https://niksms.com/api/v2",
	key:         "PASSWORD",
	username:    true,
	needsSender: true,
	text: func(ctx context.Context, api api, d Delivery) result {
		answer, status, failure := api.form[struct {
			niksmsAnswer
			// The documentation doesn't say whether the answer is inside Data.
			Data *niksmsAnswer `json:"Data"`
		}](ctx, "/send/one", url.Values{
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
			return reject(reason)
		}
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
