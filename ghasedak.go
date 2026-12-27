package payamak

import (
	"context"
	"net/http"
	"net/url"
	"regexp"
	"strconv"
	"time"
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
		if !d.At.IsZero() {
			body["sendDate"] = d.At.UTC().Format(time.RFC3339)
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
	schedules: true,
	status: func(ctx context.Context, api api, id string) (DeliveryStatus, *result) {
		messages, _, failure := ghasedakAsk[[]struct {
			Status int `json:"Status"`
		}](ctx, api, "/CheckSmsStatus?"+url.Values{"Ids": {id}, "Type": {"1"}}.Encode())
		if failure != nil {
			return "", failure
		}
		if len(messages) == 0 {
			return DeliveryUnknown, nil
		}
		switch messages[0].Status {
		case 1:
			return DeliveryFailed, nil
		case 2:
			return DeliveryBlocked, nil
		case 3:
			return DeliverySent, nil
		case 4:
			return DeliveryUndelivered, nil
		case 5:
			return DeliveryDelivered, nil
		default:
			return DeliveryUnknown, nil
		}
	},
	credit: func(ctx context.Context, api api) (Balance, *result) {
		account, status, failure := ghasedakAsk[struct {
			Credit scalar `json:"Credit"`
		}](ctx, api, "/GetAccountInformation")
		if failure != nil {
			return Balance{}, failure
		}

		return balance(account.Credit, "rial", status)
	},
	received: func(ctx context.Context, api api) ([]ReceivedMessage, *result) {
		if api.Sender == "" {
			return nil, failed("GHASEDAK_SENDER isn't set")
		}
		list, _, failure := ghasedakAsk[struct {
			Items []struct {
				ID   scalar `json:"Id"`
				Text scalar `json:"Message"`
				From scalar `json:"Sender"`
				To   scalar `json:"LineNumber"`
				At   scalar `json:"ReceiveDate"`
			} `json:"Items"`
		}](ctx, api, "/GetReceivedSmses?"+url.Values{"LineNumber": {api.Sender}, "IsRead": {"false"}}.Encode())
		if failure != nil {
			return nil, failure
		}
		messages := make([]ReceivedMessage, len(list.Items))
		for i, message := range list.Items {
			messages[i] = received(message.ID, message.From, message.To, message.Text, message.At)
		}

		return messages, nil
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
		return reject(reason, ghasedakFailure(code))
	default:
		return unsure(reason)
	}
}

// ghasedakFailure is the kind of failure that a code means. The codes are HTTP's,
// and one of their own.
func ghasedakFailure(code int) Failure {
	if code == 418 {
		return FailureNoCredit
	}

	return httpFailures[code]
}

// ghasedakAsk asks a question and returns its answer's data.
func ghasedakAsk[T any](ctx context.Context, api api, path string) (T, int, *result) {
	answer, status, failure := api.header("ApiKey", api.Key).get[struct {
		IsSuccess  *bool  `json:"IsSuccess"`
		StatusCode int    `json:"StatusCode"`
		Message    scalar `json:"Message"`
		Data       T      `json:"Data"`
	}](ctx, path)
	switch {
	case failure != nil:
	case answer.IsSuccess == nil:
		failure = unreadable(status)
	case !*answer.IsSuccess:
		failure = failed(answered(string(answer.Message), strconv.Itoa(answer.StatusCode)), ghasedakFailure(answer.StatusCode))
	}

	return answer.Data, status, failure
}
