package payamak

import (
	"context"
	"net/url"
	"strconv"
)

// https://messaging.magfa.com/ui/?public/wiki/api/http_v2
var magfa = provider{
	name:        Magfa,
	url:         "https://sms.magfa.com/api/http/sms/v2",
	key:         "PASSWORD",
	username:    true,
	needsSender: true,
	text:        first(magfaTexts),
	many:        magfaTexts,
	atOnce:      100,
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
	status: func(ctx context.Context, api api, id string) (DeliveryStatus, *result) {
		answer, status, failure := api.basicAuth().get[struct {
			Status  *int `json:"status"`
			Reports []struct {
				Status int `json:"status"`
			} `json:"dlrs"`
		}](ctx, "/statuses/"+url.PathEscape(id))
		if failure = magfaFailure(answer.Status, status, failure); failure != nil {
			return "", failure
		}
		if len(answer.Reports) == 0 {
			return DeliveryUnknown, nil
		}
		switch answer.Reports[0].Status {
		case 0:
			return DeliveryPending, nil
		case 1:
			return DeliveryDelivered, nil
		case 2:
			return DeliveryUndelivered, nil
		case 8:
			return DeliverySent, nil
		case 16:
			return DeliveryFailed, nil
		default:
			return DeliveryUnknown, nil
		}
	},
	credit: func(ctx context.Context, api api) (Balance, *result) {
		answer, status, failure := api.basicAuth().get[struct {
			Status  *int   `json:"status"`
			Balance scalar `json:"balance"`
		}](ctx, "/balance")
		if failure = magfaFailure(answer.Status, status, failure); failure != nil {
			return Balance{}, failure
		}

		return balance(answer.Balance, "", status)
	},
	received: func(ctx context.Context, api api) ([]ReceivedMessage, *result) {
		answer, status, failure := api.basicAuth().get[struct {
			Status   *int `json:"status"`
			Messages []struct {
				Text scalar `json:"body"`
				From scalar `json:"senderNumber"`
				To   scalar `json:"recipientNumber"`
				At   scalar `json:"date"`
			} `json:"messages"`
		}](ctx, "/messages/100")
		if failure = magfaFailure(answer.Status, status, failure); failure != nil {
			return nil, failure
		}
		messages := make([]ReceivedMessage, len(answer.Messages))
		for i, message := range answer.Messages {
			messages[i] = received("", message.From, message.To, message.Text, message.At)
		}

		return messages, nil
	},
}

func magfaTexts(ctx context.Context, api api, ds []Delivery) []result {
	numbers, ids := make([]string, len(ds)), make([]int64, len(ds))
	for i, d := range ds {
		numbers[i], ids[i] = d.To, d.ID
	}
	answer, status, failure := api.basicAuth().json[struct {
		Status   *int           `json:"status"`
		Messages []magfaMessage `json:"messages"`
	}](ctx, "/send", map[string]any{
		"senders":    []string{api.Sender},
		"recipients": numbers,
		"messages":   []string{ds[0].Text},
		"uids":       ids,
	})
	if failure != nil {
		return forAll(ds, *failure)
	}
	if answer.Status == nil {
		return forAll(ds, fromStatus(status))
	}
	if *answer.Status != 0 {
		return forAll(ds, magfaResult(*answer.Status))
	}

	results := make([]result, len(ds))
	for i, d := range ds {
		message := entryOf(ds, d, answer.Messages, func(message magfaMessage) bool { return isTo(message.Recipient, d) })
		switch {
		case message == nil || message.Status == nil:
			results[i] = fromStatus(status)
		case *message.Status == 0 && message.ID != "":
			results[i] = sent(string(message.ID))
		default:
			results[i] = magfaResult(*message.Status)
		}
	}

	return results
}

type magfaMessage struct {
	Status    *int   `json:"status"`
	ID        scalar `json:"id"`
	Recipient scalar `json:"recipient"`
}

func magfaResult(code int) result {
	description, known := magfaCodes[code]
	reason := answered(description, strconv.Itoa(code))
	switch {
	case code == 1 || code == 27:
		return refuse(reason)
	case code == 15 || !known:
		return unsure(reason)
	default:
		return reject(reason, magfaFailures[code])
	}
}

// magfaFailure is why a question has no answer.
func magfaFailure(code *int, status int, failure *result) *result {
	switch {
	case failure != nil:
		return failure
	case code == nil:
		return unreadable(status)
	case *code != 0:
		return failed(answered(magfaCodes[*code], strconv.Itoa(*code)), magfaFailures[*code])
	}

	return nil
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

// magfaFailures are the kinds of failure that Magfa's codes mean.
var magfaFailures = map[int]Failure{
	14: FailureNoCredit,
	18: FailureInvalidKey,
	23: FailureUnreachable,
}
