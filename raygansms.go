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
		answer, status, failure := api.basicAuth().json[struct {
			Code    *int   `json:"Code"`
			Message scalar `json:"Message"`
			Result  scalar `json:"Result"`
		}](ctx, "/SendMessage", map[string]any{
			"PhoneNumber": api.Sender,
			"Message":     d.Text,
			"Mobiles":     []string{d.To},
			"UserGroupID": strconv.FormatInt(d.ID, 10),
			// A time in the past sends the message now.
			"SendDateInTimeStamp": 0,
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
		case code >= 1001 && code <= 2009, code == 3003, code == 3004:
			return reject(reason)
		default:
			return unsure(reason)
		}
	},
}
