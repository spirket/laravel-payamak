package payamak

import (
	"context"
	"net/url"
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
}

func najvaSend(ctx context.Context, api api, path string, query url.Values) result {
	return kavenegarResult(api.form[kavenegarAnswer](ctx, "/"+url.PathEscape(api.Key)+path+"?"+query.Encode(), nil))
}
