package payamak

import (
	"context"
	"net/http"
	"net/url"
	"regexp"
	"strconv"
)

// https://ghasedak.me/docs
var ghasedak = provider{
	name: Ghasedak,
	url:  "https://gateway.ghasedak.me/rest/api/v1/WebService",
	key:  "API_KEY",
	text: func(ctx context.Context, api api, d Delivery) result {
		body := map[string]any{
			"message":           d.Text,
			"receptor":          d.To,
			"clientReferenceId": strconv.FormatInt(d.ID, 10),
		}
		if api.Sender != "" {
			body["lineNumber"] = api.Sender
		}

		return ghasedakSend(ctx, api, "/SendSingleSMS", body)
	},
	template: func(ctx context.Context, api api, d Delivery) result {
		inputs := make([]map[string]string, len(d.Params))
		for i, param := range d.Params {
			inputs[i] = map[string]string{"param": param.Name, "value": param.Value}
		}

		return ghasedakSend(ctx, api, "/SendOtpSMS", map[string]any{
			"receptors":    []map[string]string{{"mobile": d.To, "clientReferenceId": strconv.FormatInt(d.ID, 10)}},
			"templateName": d.Template,
			"inputs":       inputs,
		})
	},
	callsWithTemplates: true,
	call: func(ctx context.Context, api api, d Delivery) result {
		id := strconv.FormatInt(d.ID, 10)
		if d.Template == "" {
			body := map[string]any{
				"message": d.Text, "receptors": []string{d.To}, "clientReferenceId": id, "isVoice": true,
			}
			if api.Sender != "" {
				body["lineNumber"] = api.Sender
			}

			return ghasedakSend(ctx, api, "/SendBulkSMS", body)
		}

		body := map[string]any{
			"receptors":    []map[string]string{{"mobile": d.To, "clientReferenceId": id}},
			"templateName": d.Template,
			"isVoice":      true,
		}
		for _, param := range d.Params {
			name := param.Name
			if !ghasedakParam.MatchString(name) {
				if len(d.Params) > 1 {
					return reject("the values of a template in a call need the names param1 to param10")
				}
				name = "param1"
			}
			body[name] = param.Value
		}

		return ghasedakSend(ctx, api, "/SendOtpWithParams", body)
	},
	confirm: func(ctx context.Context, api api, d Delivery) result {
		query := url.Values{"Ids": {strconv.FormatInt(d.ID, 10)}, "Type": {"2"}}
		answer, _, failure := api.header("ApiKey", api.Key).get[struct {
			IsSuccess bool `json:"IsSuccess"`
			Data      []struct {
				MessageID scalar `json:"MessageId"`
				Status    int    `json:"Status"`
			} `json:"Data"`
		}](ctx, "/CheckSmsStatus?"+query.Encode())
		if failure != nil || !answer.IsSuccess || len(answer.Data) == 0 {
			return unsure("")
		}

		message := answer.Data[0]
		switch message.Status {
		case 1:
			return reject("the message was canceled")
		case 2:
			return refuse("the number is on the blacklist")
		case 3, 4, 5:
			return sent(string(message.MessageID))
		default:
			return unsure("")
		}
	},
}

// ghasedakParam matches the names of a template's values in a call.
var ghasedakParam = regexp.MustCompile(`^param([1-9]|10)$`)

func ghasedakSend(ctx context.Context, api api, path string, body any) result {
	answer, status, failure := api.header("ApiKey", api.Key).json[struct {
		IsSuccess  bool   `json:"IsSuccess"`
		StatusCode *int   `json:"StatusCode"`
		Message    scalar `json:"Message"`
		Data       struct {
			MessageID scalar `json:"MessageId"`
			Items     []struct {
				MessageID scalar `json:"MessageId"`
			} `json:"Items"`
			Receptors []struct {
				MessageID scalar `json:"MessageId"`
			} `json:"Receptors"`
		} `json:"Data"`
	}](ctx, path, body)
	if failure != nil {
		return *failure
	}
	if answer.StatusCode == nil {
		return fromStatus(status)
	}

	id := answer.Data.MessageID
	if len(answer.Data.Items) > 0 {
		id = answer.Data.Items[0].MessageID
	}
	if len(answer.Data.Receptors) > 0 {
		id = answer.Data.Receptors[0].MessageID
	}
	code := *answer.StatusCode
	reason := answered(string(answer.Message), strconv.Itoa(code))
	switch {
	case answer.IsSuccess && code == http.StatusOK && id != "":
		return sent(string(id))
	case code >= 400 && code < 451:
		return reject(reason)
	default:
		return unsure(reason)
	}
}
