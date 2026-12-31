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

// kavenegarTokens has the names of a template's values, for Najva too.
var kavenegarTokens = []string{"token", "token2", "token3", "token10", "token20"}

// https://kavenegar.com/rest.html
var kavenegar = provider{
	name:       Kavenegar,
	url:        "https://api.kavenegar.com/v1",
	key:        "API_KEY",
	positional: true,
	text:       first(kavenegarTexts),
	many:       kavenegarTexts,
	atOnce:     200,
	template: func(ctx context.Context, api api, d Delivery) result {
		form, failure := kavenegarTemplate(d, []int{0, 0, 0, 5, 8})
		if failure != nil {
			return *failure
		}

		return kavenegarSend(ctx, api, "/verify/lookup.json", form)
	},
	callsWithTemplates: true,
	call: func(ctx context.Context, api api, d Delivery) result {
		if d.Template == "" {
			return kavenegarCall(ctx, api, d)
		}
		form, failure := kavenegarTemplate(d, []int{0, 0, 0, 5, 8})
		if failure != nil {
			return *failure
		}
		form.Set("type", "call")

		return kavenegarSend(ctx, api, "/verify/lookup.json", form)
	},
	// Kavenegar doesn't send a localid twice. It returns the first message.
	confirm: func(ctx context.Context, api api, d Delivery) result {
		switch {
		case d.Template != "":
			return unsure("")
		case d.Voice:
			return repeated(kavenegarCall(ctx, api, d))
		}

		return repeated(kavenegarTexts(ctx, api, []Delivery{d})[0])
	},
	schedules: true,
	status: func(ctx context.Context, api api, id string) (DeliveryStatus, *result) {
		return kavenegarStatus(api.form[kavenegarAnswer](ctx, "/"+url.PathEscape(api.Key)+"/sms/status.json", url.Values{"messageid": {id}}))
	},
	credit: func(ctx context.Context, api api) (Balance, *result) {
		answer, status, failure := api.form[struct {
			Return  *kavenegarReturn `json:"return"`
			Entries struct {
				Credit scalar `json:"remaincredit"`
			} `json:"entries"`
		}](ctx, "/"+url.PathEscape(api.Key)+"/account/info.json", nil)
		if failure != nil {
			return Balance{}, failure
		}
		if failure := answer.Return.failure(status); failure != nil {
			return Balance{}, failure
		}

		return balance(answer.Entries.Credit, "rial", status)
	},
	received: func(ctx context.Context, api api) ([]ReceivedMessage, *result) {
		if api.Sender == "" {
			return nil, failed("KAVENEGAR_SENDER isn't set")
		}

		return kavenegarInbox(api.form[kavenegarReceived](ctx, "/"+url.PathEscape(api.Key)+"/sms/receive.json",
			url.Values{"linenumber": {api.Sender}, "isread": {"0"}}))
	},
}

func kavenegarTexts(ctx context.Context, api api, ds []Delivery) []result {
	ids := make([]string, len(ds))
	for i, d := range ds {
		ids[i] = strconv.FormatInt(d.ID, 10)
	}
	form := url.Values{"receptor": {destinations(ds)}, "message": {ds[0].Text}, "localid": {strings.Join(ids, ",")}}
	if api.Sender != "" {
		form.Set("sender", api.Sender)
	}
	if !ds[0].At.IsZero() {
		form.Set("date", strconv.FormatInt(ds[0].At.Unix(), 10))
	}
	answer, status, failure := api.form[kavenegarAnswer](ctx, "/"+url.PathEscape(api.Key)+"/sms/send.json", form)

	return kavenegarResults(ds, answer, status, failure)
}

func kavenegarCall(ctx context.Context, api api, d Delivery) result {
	return kavenegarSend(ctx, api, "/call/maketts.json", url.Values{
		"receptor": {d.To}, "message": {d.Text}, "localid": {strconv.FormatInt(d.ID, 10)},
	})
}

// kavenegarTemplate has a template's request. spaces says how many spaces the
// provider takes in each of kavenegarTokens.
func kavenegarTemplate(d Delivery, spaces []int) (url.Values, *result) {
	form := url.Values{"receptor": {d.To}, "template": {d.Template}}
	for i, param := range d.Params {
		if own := slices.Index(kavenegarTokens, param.Name); own >= 0 {
			i = own
		} else if i > 2 {
			failure := reject("the template's values after the third need the names token10 and token20")

			return nil, &failure
		}
		form.Set(kavenegarTokens[i], kavenegarValue(param.Value, spaces[i]))
	}

	return form, nil
}

// kavenegarValue puts no-break spaces in a value with more spaces than the provider
// takes. They look the same on a phone, and with normal ones the message is
// sure to be refused.
func kavenegarValue(value string, spaces int) string {
	words := strings.Fields(value)
	if len(words)-1 > spaces {
		return strings.Join(words, "\u00a0")
	}

	return strings.Join(words, " ")
}

func kavenegarSend(ctx context.Context, api api, path string, form url.Values) result {
	answer, status, failure := api.form[kavenegarAnswer](ctx, "/"+url.PathEscape(api.Key)+path, form)

	return kavenegarResults([]Delivery{{}}, answer, status, failure)[0]
}

type kavenegarAnswer struct {
	Return  *kavenegarReturn `json:"return"`
	Entries kavenegarEntries `json:"entries"`
}

// kavenegarEntries is a list, or one message without a list, as a call has it.
type kavenegarEntries []kavenegarEntry

type kavenegarEntry struct {
	MessageID  scalar `json:"messageid"`
	Receptor   scalar `json:"receptor"`
	Status     int    `json:"status"`
	StatusText scalar `json:"statustext"`
}

// UnmarshalJSON implements [json.Unmarshaler].
func (e *kavenegarEntries) UnmarshalJSON(data []byte) error {
	if data[0] == '{' {
		data = slices.Concat([]byte("["), data, []byte("]"))
	}
	type plain kavenegarEntries

	return json.Unmarshal(data, (*plain)(e), json.MatchCaseInsensitiveNames(true))
}

// kavenegarResults reads what became of each message, for Najva too.
func kavenegarResults(ds []Delivery, answer kavenegarAnswer, status int, failure *result) []result {
	if failure != nil {
		return forAll(ds, *failure)
	}
	if answer.Return == nil || answer.Return.Status == nil {
		return forAll(ds, fromStatus(status))
	}

	code := *answer.Return.Status
	reason := answered(string(answer.Return.Message), strconv.Itoa(code))
	switch {
	case code == 411:
		return forAll(ds, refuse(reason))
	case code == 431:
		return forAll(ds, reject(answered("a value of the template has a space, a line break, or an underscore. A value with spaces needs %token10 or %token20 in the template", "431")))
	case code >= 500:
		return forAll(ds, unsure(reason))
	case code != http.StatusOK:
		return forAll(ds, reject(reason, kavenegarFailures[code]))
	}

	results := make([]result, len(ds))
	for i, d := range ds {
		results[i] = fromStatus(status)
		entry := entryOf(ds, d, answer.Entries, func(entry kavenegarEntry) bool { return isTo(entry.Receptor, d) })
		if entry != nil && entry.MessageID != "" {
			results[i] = kavenegarResult(*entry)
		}
	}

	return results
}

func kavenegarResult(entry kavenegarEntry) result {
	reason := answered(string(entry.StatusText), strconv.Itoa(entry.Status))
	if entry.MessageID == "0" {
		return refuse(reason)
	}
	switch entry.Status {
	case 6, 11, 13, 100:
		return reject(reason)
	case 14:
		return refuse(reason)
	default:
		return sent(string(entry.MessageID))
	}
}

// kavenegarStatus reads a message's status, for Najva too.
func kavenegarStatus(answer kavenegarAnswer, status int, failure *result) (DeliveryStatus, *result) {
	switch {
	case failure != nil:
		return "", failure
	case answer.Return.failure(status) != nil:
		return "", answer.Return.failure(status)
	case len(answer.Entries) == 0:
		return DeliveryUnknown, nil
	}
	switch answer.Entries[0].Status {
	case 1, 2:
		return DeliveryPending, nil
	case 4, 5:
		return DeliverySent, nil
	case 10:
		return DeliveryDelivered, nil
	case 11:
		return DeliveryUndelivered, nil
	case 14:
		return DeliveryBlocked, nil
	case 6, 13:
		return DeliveryFailed, nil
	default:
		return DeliveryUnknown, nil
	}
}

// kavenegarInbox reads the received messages, for Najva too.
func kavenegarInbox(answer kavenegarReceived, status int, failure *result) ([]ReceivedMessage, *result) {
	if failure == nil {
		failure = answer.Return.failure(status)
	}
	if failure != nil {
		return nil, failure
	}
	messages := make([]ReceivedMessage, len(answer.Entries))
	for i, entry := range answer.Entries {
		messages[i] = received(entry.MessageID, entry.Sender, entry.Receptor, entry.Message, entry.Date)
	}

	return messages, nil
}

// kavenegarReturn is about the whole request. Without a status, its answer can't be
// read.
type kavenegarReturn struct {
	Status  *int   `json:"status"`
	Message scalar `json:"message"`
}

// failure is what it means for a question. It is nil when there is an answer.
func (r *kavenegarReturn) failure(status int) *result {
	switch {
	case r == nil || r.Status == nil:
		return unreadable(status)
	case *r.Status != http.StatusOK:
		return failed(answered(string(r.Message), strconv.Itoa(*r.Status)), kavenegarFailures[*r.Status])
	default:
		return nil
	}
}

type kavenegarReceived struct {
	Return  *kavenegarReturn `json:"return"`
	Entries []struct {
		MessageID scalar `json:"messageid"`
		Message   scalar `json:"message"`
		Sender    scalar `json:"sender"`
		Receptor  scalar `json:"receptor"`
		Date      scalar `json:"date"`
	} `json:"entries"`
}

// kavenegarFailures are the kinds of failure that the codes mean, for Najva too.
var kavenegarFailures = map[int]Failure{
	403: FailureInvalidKey,
	409: FailureUnreachable,
	418: FailureNoCredit,
	424: FailureTemplateMissing,
	429: FailureRateLimited,
	451: FailureRateLimited,
}
