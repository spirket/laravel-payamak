package payamak

import (
	"cmp"
	"context"
	"encoding/xml"
	"net/http"
	"net/url"
	"strconv"
	"strings"
)

// Melipayamak and Farapayamak are two accounts of one API.
//
// https://www.melipayamak.com/api/ and https://farapayamak.ir/content/webservice/
var (
	melipayamak = melipayamakWithCalls()
	farapayamak = payamakPanel(Farapayamak)
)

// Only Melipayamak's documentation has voice calls:
// https://www.melipayamak.com/api/sendspeechtext/
func melipayamakWithCalls() provider {
	p := payamakPanel(Melipayamak)
	p.callURL = "https://api.payamak-panel.com/post/Voice.asmx"
	p.call = func(ctx context.Context, api api, d Delivery) result {
		form := url.Values{"username": {api.Username}, "password": {api.Key}, "text": {d.Text}, "to": {d.To}}
		res, failure := exchange(ctx, api.client.Form(form).Post, api.URL+"/SendSpeechText")
		if failure != nil {
			return *failure
		}
		// The answer is XML with one value: <string xmlns="...">123</string>
		var value string
		if res.Status != http.StatusOK || xml.Unmarshal(res.Body, &value) != nil {
			return fromStatus(res.Status)
		}

		value = strings.TrimSpace(value)
		code, err := strconv.Atoi(value)
		message, known := payamakPanelCodes[code]
		switch {
		case value == "1" || len(value) >= 10 && strings.Trim(value, "0123456789") == "":
			return sent(value)
		case err != nil || !known:
			return unsure(answered("", value))
		case code == 18:
			return refuse(answered(message, value))
		default:
			return reject(answered(message, value), payamakPanelFailures[code])
		}
	}

	return p
}

func payamakPanel(name string) provider {
	return provider{
		name:            name,
		url:             "https://rest.payamak-panel.com/api/SendSMS",
		key:             "API_KEY",
		username:        true,
		numericTemplate: true,
		needsSender:     true,
		positional:      true,
		text: func(ctx context.Context, api api, d Delivery) result {
			return payamakPanelSend(ctx, api, name, "/SendSMS", map[string]any{
				"username": api.Username,
				"password": api.Key,
				"to":       d.To,
				"from":     api.Sender,
				"text":     d.Text,
				"isflash":  false,
			})
		},
		template: func(ctx context.Context, api api, d Delivery) result {
			text := strings.Join(values(d), ";")
			if strings.Count(text, ";") >= max(len(d.Params), 1) {
				return reject("a value of the template has a semicolon, which separates the values here")
			}

			return payamakPanelSend(ctx, api, name, "/BaseServiceNumber", map[string]any{
				"username": api.Username,
				"password": api.Key,
				"text":     text,
				"to":       d.To,
				"bodyId":   number(d.Template),
			})
		},
		status: func(ctx context.Context, api api, id string) (DeliveryStatus, *result) {
			code, _, failure := payamakPanelAsk(ctx, api, "/GetDeliveries2", map[string]any{
				"username": api.Username, "password": api.Key, "recID": id,
			})
			if failure != nil {
				return "", failure
			}
			switch code {
			case "400":
				return DeliveryPending, nil
			case "0", "8", "200":
				return DeliverySent, nil
			case "1":
				return DeliveryDelivered, nil
			case "2":
				return DeliveryUndelivered, nil
			case "35":
				return DeliveryBlocked, nil
			case "3", "16", "300", "500":
				return DeliveryFailed, nil
			default:
				return DeliveryUnknown, nil
			}
		},
		credit: func(ctx context.Context, api api) (Balance, *result) {
			amount, status, failure := payamakPanelAsk(ctx, api, "/GetCredit", map[string]any{
				"username": api.Username, "password": api.Key,
			})
			if failure != nil {
				return Balance{}, failure
			}

			return balance(amount, "messages", status)
		},
	}
}

// payamakPanelAsk asks a question and returns its answer's value.
func payamakPanelAsk(ctx context.Context, api api, path string, body any) (scalar, int, *result) {
	answer, status, failure := api.json[payamakPanelAnswer](ctx, path, body)
	switch {
	case failure != nil:
		return "", status, failure
	case answer.Value == nil || answer.Status == nil:
		return "", status, unreadable(status)
	case *answer.Status != 1:
		return "", status, failed(answered(cmp.Or(payamakPanelCodes[*answer.Status], string(answer.Text)), strconv.Itoa(*answer.Status)), payamakPanelFailures[*answer.Status])
	}

	return *answer.Value, status, nil
}

type payamakPanelAnswer struct {
	Value  *scalar `json:"Value"`
	Status *int    `json:"RetStatus"`
	Text   scalar  `json:"StrRetStatus"`
}

func payamakPanelSend(ctx context.Context, api api, name, path string, body any) result {
	answer, status, failure := api.json[payamakPanelAnswer](ctx, path, body)
	if failure != nil {
		return *failure
	}
	if answer.Value == nil || answer.Status == nil {
		return fromStatus(status)
	}

	value := string(*answer.Value)
	code, err := strconv.Atoi(value)
	isID := isNumber(value) && len(value) > 3
	if isID && *answer.Status == 1 {
		return sent(value)
	}
	if err != nil || isID {
		code = *answer.Status
	}
	// Melipayamak's 35 is the blacklist. Farapayamak's is any wrong input.
	if name == Melipayamak && (code == 35 || *answer.Status == 35) {
		return refuse(answered("the number is on the blacklist", "35"))
	}

	message, known := payamakPanelCodes[code]
	if !known {
		message = string(answer.Text)
	}
	reason := answered(message, strconv.Itoa(code))
	switch {
	case code == 18:
		return refuse(reason)
	case code == -6, code == -100, !known && *answer.Status == 1:
		return unsure(reason)
	default:
		return reject(reason, payamakPanelFailures[code])
	}
}

// payamakPanelCodes describes the codes, which come without a text.
var payamakPanelCodes = map[int]string{
	-112: "the account's access is off",
	-111: "the server's IP address isn't allowed",
	-110: "an API key is needed in place of the password",
	-109: "the allowed IP addresses must be set in the panel",
	-108: "the server's IP address is blocked",
	-100: "the provider had an internal error",
	-10:  "a value of the template has a link, an IP address, or an email address",
	-7:   "the sender line has a problem",
	-6:   "the provider had an internal error",
	-5:   "the values don't match the template",
	-4:   "the template doesn't exist or isn't approved",
	-3:   "the sender line isn't defined",
	-2:   "only one number is allowed",
	-1:   "the account can't use this web service",
	0:    "the username or the API key is wrong",
	2:    "the account doesn't have enough credit",
	3:    "the daily limit is reached",
	4:    "the volume limit is reached",
	5:    "the sender line is wrong",
	6:    "the provider is updating its system",
	7:    "the text has a filtered word",
	9:    "public lines can't send through the web service",
	10:   "the account isn't active",
	11:   "the message wasn't sent",
	12:   "the account's documents aren't complete",
	14:   "the text has a link",
	15:   "a message to more than one number needs «لغو11» at its end",
	16:   "the message has no recipient",
	17:   "the text is empty",
	18:   "the number is wrong",
	19:   "the limit of the web service is reached",
}

// payamakPanelFailures are the kinds of failure that the codes mean.
var payamakPanelFailures = map[int]Failure{
	-110: FailureInvalidKey,
	-4:   FailureTemplateMissing,
	0:    FailureInvalidKey,
	2:    FailureNoCredit,
	3:    FailureRateLimited,
	4:    FailureRateLimited,
	6:    FailureUnreachable,
	19:   FailureRateLimited,
}
