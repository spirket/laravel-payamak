package payamak

import (
	"context"
	"encoding/json/v2"
	"net/http"
	"net/url"
	"slices"
	"strconv"
	"strings"
)

// https://hub.amootsoft.com/payamak/docs/
var amoot = provider{
	name:            Amoot,
	url:             "https://portal.amootsms.com/rest",
	key:             "API_KEY",
	numericTemplate: true,
	needsSender:     true,
	positional:      true,
	text:            first(amootTexts),
	many:            amootTexts,
	// The documentation has no limit.
	atOnce: 100,
	template: func(ctx context.Context, api api, d Delivery) result {
		text := strings.Join(values(d), ",")
		if strings.Count(text, ",") >= max(len(d.Params), 1) {
			return reject("a value of the template has a comma, which separates the values here")
		}
		path, form := "/SendWithPattern", url.Values{
			"Mobile":        {d.To[1:]},
			"PatternCodeID": {d.Template},
			"PatternValues": {text},
		}
		if api.Sender != "" && api.Sender != "public" {
			path = "/SendWithPatternOWN"
			form.Set("LineNumber", api.Sender)
		}

		return amootSend(ctx, api, []Delivery{d}, path, form)[0]
	},
	status: func(ctx context.Context, api api, id string) (DeliveryStatus, *result) {
		answer, status, failure := api.header("Authorization", api.Key).form[struct {
			Status scalar `json:"Status"`
			Data   struct {
				Type scalar `json:"DeliveryType"`
			} `json:"Data"`
		}](ctx, "/GetDelivery", url.Values{"MessageID": {id}})
		if failure = amootFailure(answer.Status, status, failure); failure != nil {
			return "", failure
		}
		// The documentation has no list of these codes. This one is from
		// https://github.com/datamweb/sms-rocket.
		switch answer.Data.Type {
		case "400", "900":
			return DeliveryPending, nil
		case "0", "8", "200", "501", "502":
			return DeliverySent, nil
		case "1":
			return DeliveryDelivered, nil
		case "2":
			return DeliveryUndelivered, nil
		case "35":
			return DeliveryBlocked, nil
		case "3", "16", "300", "950", "951", "952":
			return DeliveryFailed, nil
		default:
			return DeliveryUnknown, nil
		}
	},
	credit: func(ctx context.Context, api api) (Balance, *result) {
		answer, status, failure := api.header("Authorization", api.Key).form[struct {
			Status scalar `json:"Status"`
			Credit scalar `json:"RemaindCredit"`
		}](ctx, "/AccountStatus", url.Values{})
		if failure = amootFailure(answer.Status, status, failure); failure != nil {
			return Balance{}, failure
		}

		return balance(answer.Credit, "rial", status)
	},
	received: func(ctx context.Context, api api) ([]ReceivedMessage, *result) {
		answer, status, failure := api.header("Authorization", api.Key).form[struct {
			Status   scalar `json:"Status"`
			Messages []struct {
				ID   scalar `json:"ReceiveMessageID"`
				From scalar `json:"Mobile"`
				To   scalar `json:"LineNumber"`
				Text scalar `json:"SMSMessageText"`
				At   scalar `json:"RecieveDateTime"`
			} `json:"Data"`
		}](ctx, "/RecieveNewMessages", url.Values{"Count": {"100"}})
		if failure = amootFailure(answer.Status, status, failure); failure != nil {
			return nil, failure
		}
		messages := make([]ReceivedMessage, len(answer.Messages))
		for i, message := range answer.Messages {
			messages[i] = received(message.ID, message.From, message.To, message.Text, message.At)
		}

		return messages, nil
	},
}

func amootFailure(state scalar, status int, failure *result) *result {
	switch {
	case failure != nil:
		return failure
	case state == "":
		return unreadable(status)
	case state != "Success":
		return failed("the answer's status is "+string(state), amootFailures[string(state)])
	}

	return nil
}

func amootTexts(ctx context.Context, api api, ds []Delivery) []result {
	numbers := make([]string, len(ds))
	for i, d := range ds {
		numbers[i] = d.To[1:]
	}

	return amootSend(ctx, api, ds, "/SendSimple", url.Values{
		// A time in the past sends the message now. This one is the documentation's.
		"SendDateTime":   {"2020-01-01 12:00:00"},
		"SMSMessageText": {ds[0].Text},
		"LineNumber":     {api.Sender},
		"Mobiles":        {strings.Join(numbers, ",")},
	})
}

// amootMessages is a list, or one message without a list, as a template has it.
type amootMessages []amootMessage

type amootMessage struct {
	Mobile scalar `json:"Mobile"`
	ID     scalar `json:"MessageID"`
	Status scalar `json:"Status"`
}

// UnmarshalJSON implements [json.Unmarshaler].
func (m *amootMessages) UnmarshalJSON(data []byte) error {
	switch data[0] {
	case '{':
		data = slices.Concat([]byte("["), data, []byte("]"))
	case '[':
	default:
		return nil
	}
	type plain amootMessages

	return json.Unmarshal(data, (*plain)(m), json.MatchCaseInsensitiveNames(true))
}

func amootSend(ctx context.Context, api api, ds []Delivery, path string, form url.Values) []result {
	answer, status, failure := api.header("Authorization", api.Key).form[struct {
		Status scalar        `json:"Status"`
		Data   amootMessages `json:"Data"`
	}](ctx, path, form)
	if failure != nil {
		return forAll(ds, *failure)
	}

	results := make([]result, len(ds))
	for i, d := range ds {
		var message amootMessage
		if found := entryOf(ds, d, answer.Data, func(message amootMessage) bool { return isTo(message.Mobile, d) }); found != nil {
			message = *found
		}
		state := answer.Status
		if state == "Success" && message.Status != "" {
			state = message.Status
		}
		switch {
		case state == "" || state == "Success" && message.ID == "":
			results[i] = fromStatus(status)
		case state == "Success":
			results[i] = sent(string(message.ID))
		case status >= http.StatusInternalServerError:
			results[i] = unsure(answered(string(state), strconv.Itoa(status)))
		default:
			results[i] = reject("the message's status is "+string(state), amootFailures[string(state)])
		}
	}

	return results
}

// amootFailures are the kinds of failure that Amoot's codes mean.
var amootFailures = map[string]Failure{
	"NotEnoughCredit":            FailureNoCredit,
	"UserNameOrPassword_Invalid": FailureInvalidKey,
}
