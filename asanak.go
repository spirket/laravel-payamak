package payamak

import (
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"net/http"
	"strconv"
)

// https://asanak.com/api-docs
var asanak = provider{
	name:            Asanak,
	url:             "https://sms.asanak.ir/webservice/v2rest",
	key:             "PASSWORD",
	username:        true,
	numericTemplate: true,
	needsSender:     true,
	text:            first(asanakTexts),
	many:            asanakTexts,
	// The documentation has no limit.
	atOnce: 100,
	template: func(ctx context.Context, api api, d Delivery) result {
		return asanakSend(ctx, api, []Delivery{d}, "/template", map[string]any{
			"username":    api.Username,
			"password":    api.Key,
			"template_id": number(d.Template),
			"destination": d.To,
			"parameters":  named(d),
		})[0]
	},
	credit: func(ctx context.Context, api api) (Balance, *result) {
		answer, status, failure := api.json[struct {
			Meta struct {
				Status  *int   `json:"status"`
				Message scalar `json:"message"`
			} `json:"meta"`
			Data jsontext.Value `json:"data"`
		}](ctx, "/getrialcredit", map[string]any{"username": api.Username, "password": api.Key})
		switch {
		case failure != nil:
			return Balance{}, failure
		case answer.Meta.Status == nil:
			return Balance{}, unreadable(status)
		case *answer.Meta.Status != http.StatusOK:
			return Balance{}, failed(answered(string(answer.Meta.Message), strconv.Itoa(*answer.Meta.Status)), asanakFailures[*answer.Meta.Status])
		}
		var data struct {
			Credit scalar `json:"credit"`
		}
		if err := json.Unmarshal(answer.Data, &data); err != nil {
			return Balance{}, unreadable(status)
		}

		return balance(data.Credit, "rial", status)
	},
	callURL:        "https://callapi.asanak.com/v1",
	callsReadCodes: true,
	call: func(ctx context.Context, api api, d Delivery) result {
		answer, status, failure := api.json[struct {
			Success bool   `json:"success"`
			CallID  scalar `json:"call_id"`
		}](ctx, "/call/otp", map[string]any{
			"username":    api.Username,
			"password":    api.Key,
			"code":        d.Text,
			"destination": d.To,
		})
		if failure != nil {
			return *failure
		}
		if !answer.Success || answer.CallID == "" {
			return fromStatus(status)
		}

		return sent(string(answer.CallID))
	},
}

func asanakTexts(ctx context.Context, api api, ds []Delivery) []result {
	return asanakSend(ctx, api, ds, "/sendsms", map[string]any{
		"username":    api.Username,
		"password":    api.Key,
		"source":      api.Sender,
		"destination": destinations(ds),
		"message":     ds[0].Text,
	})
}

func asanakSend(ctx context.Context, api api, ds []Delivery, path string, body any) []result {
	answer, status, failure := api.json[struct {
		Meta struct {
			Status  *int   `json:"status"`
			Message scalar `json:"message"`
		} `json:"meta"`
		Data jsontext.Value `json:"data"`
	}](ctx, path, body)
	if failure != nil {
		return forAll(ds, *failure)
	}
	if answer.Meta.Status == nil {
		return forAll(ds, fromStatus(status))
	}

	code := *answer.Meta.Status
	reason := answered(string(answer.Meta.Message), strconv.Itoa(code))
	switch code {
	case http.StatusOK:
		// data is the list of IDs here, in the order of the numbers, and something else
		// when there is a mistake.
		var ids []scalar
		results := forAll(ds, fromStatus(status))
		if err := json.Unmarshal(answer.Data, &ids); err != nil || len(ids) != len(ds) && len(ds) > 1 {
			return results
		}
		for i := range min(len(ds), len(ids)) {
			if ids[i] != "" {
				results[i] = sent(string(ids[i]))
			}
		}

		return results
	case 1010:
		return forAll(ds, refuse(reason))
	case 429, 1002, 1005, 1006, 1008, 1009, 1013, 1014, 1015:
		return forAll(ds, reject(reason, asanakFailures[code]))
	default:
		return forAll(ds, unsure(reason))
	}
}

// asanakFailures are the kinds of failure that Asanak's codes mean.
var asanakFailures = map[int]Failure{
	429:  FailureRateLimited,
	1002: FailureInvalidKey,
	1006: FailureNoCredit,
}
