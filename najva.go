package payamak

import (
	"context"
	"net/http"
	"net/url"
	"strconv"
)

// Najva's API is Kavenegar's, but it reads the values from the address, and it
// takes one space less in token10.
//
// https://developers.najva.com/
var najva = provider{
	name:                Najva,
	url:                 "https://sms.najva.com/v1",
	key:                 "API_KEY",
	templatesNeedSender: true,
	positional:          true,
	text: func(ctx context.Context, api api, d Delivery) result {
		query := url.Values{"receptor": {d.To}, "message": {d.Text}}
		if api.Sender != "" {
			query.Set("sender", api.Sender)
		}
		if !d.At.IsZero() {
			query.Set("date", strconv.FormatInt(d.At.Unix(), 10))
		}

		return najvaSend(ctx, api, "/sms/send.json", query)
	},
	template: func(ctx context.Context, api api, d Delivery) result {
		query, failure := kavenegarTemplate(d, []int{0, 0, 0, 4, 8})
		if failure != nil {
			return *failure
		}
		query.Set("sender", api.Sender)

		return najvaSend(ctx, api, "/verify/lookup.json", query)
	},
	schedules: true,
	status: func(ctx context.Context, api api, id string) (DeliveryStatus, *result) {
		return kavenegarStatus(api.form[kavenegarAnswer](ctx, najvaPath(api, "/sms/status.json", url.Values{"messageid": {id}}), nil))
	},
	credit: func(ctx context.Context, api api) (Balance, *result) {
		answer, status, failure := api.get[struct {
			Return  *kavenegarReturn `json:"return"`
			Entries struct {
				Balance scalar `json:"balance"`
			} `json:"entries"`
		}](ctx, najvaPath(api, "/balance.json", nil))
		if failure != nil {
			return Balance{}, failure
		}
		if answer.Return != nil && answer.Return.Status != http.StatusOK {
			return Balance{}, failed(answered(string(answer.Return.Message), strconv.Itoa(answer.Return.Status)))
		}

		return balance(answer.Entries.Balance, "", status)
	},
	received: func(ctx context.Context, api api) ([]ReceivedMessage, *result) {
		if api.Sender == "" {
			return nil, failed("NAJVA_SENDER isn't set")
		}

		return kavenegarInbox(api.form[kavenegarReceived](ctx, najvaPath(api, "/sms/receive.json",
			url.Values{"linenumber": {api.Sender}, "isread": {"0"}}), nil))
	},
}

func najvaSend(ctx context.Context, api api, path string, query url.Values) result {
	return kavenegarResult(api.form[kavenegarAnswer](ctx, najvaPath(api, path, query), nil))
}

func najvaPath(api api, path string, query url.Values) string {
	path = "/" + url.PathEscape(api.Key) + path
	if len(query) > 0 {
		path += "?" + query.Encode()
	}

	return path
}
