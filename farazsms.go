package payamak

import (
	"context"
	"strconv"
)

// https://docs.farazsms.com/
var farazsms = provider{
	name:                FarazSMS,
	url:                 "https://api.iranpayamak.com/ws/v1",
	key:                 "API_KEY",
	needsSender:         true,
	templatesNeedSender: true,
	text:                farazsmsSend,
	template:            farazsmsSend,
	callsReadCodes:      true,
	call:                farazsmsSend,
	// The same Idempotency-Key gets the first answer again, not a new message.
	confirm: func(ctx context.Context, api api, d Delivery) result { return repeated(farazsmsSend(ctx, api, d)) },
}

func farazsmsSend(ctx context.Context, api api, d Delivery) result {
	path, body := "/sms/simple", map[string]any{
		"text":          d.Text,
		"recipients":    []string{d.To},
		"line_number":   api.Sender,
		"number_format": "english",
	}
	switch {
	case d.Voice:
		path, body = "/voice-otp/send", map[string]any{"recipient": d.To, "code": d.Text}
	case d.Template != "":
		path, body = "/sms/pattern", map[string]any{
			"code":          d.Template,
			"attributes":    named(d),
			"recipient":     d.To,
			"line_number":   api.Sender,
			"number_format": "english",
		}
	}

	key := "payamak-" + strconv.FormatInt(d.ID, 10)
	answer, status, failure := api.header("Api-Key", api.Key).header("Idempotency-Key", key).json[struct {
		Status  string `json:"status"`
		Message scalar `json:"message"`
		Data    *struct {
			ID     scalar `json:"id"`
			Status string `json:"status"`
		} `json:"data"`
	}](ctx, path, body)
	if failure != nil {
		return *failure
	}

	switch {
	case status >= 300 || answer.Status == "error":
		failure := fromStatus(status)
		if status < 300 {
			failure.outcome = rejected
		}
		if answer.Message != "" {
			failure.reason = answered(string(answer.Message), strconv.Itoa(status))
		}

		return failure
	case answer.Status != "success" || answer.Data == nil || answer.Data.ID == "":
		return fromStatus(status)
	}
	switch answer.Data.Status {
	case "rejected", "insufficient-balance", "cancelled", "canceled":
		return reject("the message's status is " + answer.Data.Status)
	default:
		return sent(string(answer.Data.ID))
	}
}
