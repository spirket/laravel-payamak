package payamak

import (
	"context"
	"strconv"
)

// https://messaging.magfa.com/ui/?public/wiki/api/http_v2
var magfa = provider{
	name:        Magfa,
	url:         "https://sms.magfa.com/api/http/sms/v2",
	key:         "PASSWORD",
	username:    true,
	needsSender: true,
	text: func(ctx context.Context, api api, d Delivery) result {
		answer, status, failure := api.basicAuth().json[struct {
			Status   *int `json:"status"`
			Messages []struct {
				Status *int   `json:"status"`
				ID     scalar `json:"id"`
			} `json:"messages"`
		}](ctx, "/send", map[string]any{
			"senders":    []string{api.Sender},
			"recipients": []string{d.To},
			"messages":   []string{d.Text},
			"uids":       []int64{d.ID},
		})
		if failure != nil {
			return *failure
		}
		if answer.Status == nil {
			return fromStatus(status)
		}

		code := *answer.Status
		if code == 0 {
			if len(answer.Messages) == 0 || answer.Messages[0].Status == nil {
				return fromStatus(status)
			}
			message := answer.Messages[0]
			if code = *message.Status; code == 0 && message.ID != "" {
				return sent(string(message.ID))
			}
		}

		description, known := magfaCodes[code]
		reason := answered(description, strconv.Itoa(code))
		switch {
		case code == 1 || code == 27:
			return refuse(reason)
		case code == 15 || !known:
			return unsure(reason)
		default:
			return reject(reason)
		}
	},
	confirm: func(ctx context.Context, api api, d Delivery) result {
		answer, _, failure := api.basicAuth().get[struct {
			Status *int   `json:"status"`
			MID    scalar `json:"mid"`
		}](ctx, "/mid/"+strconv.FormatInt(d.ID, 10))
		if failure != nil || answer.Status == nil || *answer.Status != 0 || answer.MID == "" || answer.MID == "-1" {
			return unsure("")
		}

		return sent(string(answer.MID))
	},
}

var magfaCodes = map[int]string{
	1:  "the number is wrong",
	2:  "the sender line is wrong",
	8:  "messages can't be sent at this hour",
	13: "the text is empty",
	14: "the account doesn't have enough credit",
	15: "the provider had an internal error",
	16: "the account isn't active",
	17: "the account's time is over",
	18: "the username, the domain, or the password is wrong",
	20: "the sender line belongs to someone else",
	23: "the provider is busy",
	27: "the number is on the operator's blacklist",
	28: "the number's prefix is blocked",
	29: "the server's IP address isn't allowed",
	30: "the text is too long",
	31: "the request can't be read",
	33: "the receiver blocked the sender line",
	35: "the text has a character that isn't allowed",
}
