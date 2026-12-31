package payamak

import (
	"cmp"
	"context"
	"encoding/json/v2"
	"errors"
	"net/http"
	"net/http/httptrace"
	"net/url"
	"slices"
	"strconv"
	"strings"
	"sync/atomic"

	"go.laravel.com/httpclient"
)

// outcome is what became of a message at one provider.
type outcome int

const (
	// unknown means that the message may have been sent.
	unknown outcome = iota
	accepted
	// rejected means that the message wasn't sent, and another provider can.
	rejected
	// refused means that the number is the problem, for every provider.
	refused
)

type result struct {
	outcome outcome
	id      string
	reason  string
	// failure is empty when the message was sent.
	failure Failure
}

func sent(id string) result { return result{outcome: accepted, id: id} }

// reject takes the kind of failure from a provider's codes. Without one that they
// have, it is [FailureRejected].
func reject(reason string, failure ...Failure) result {
	return result{outcome: rejected, reason: reason, failure: cmp.Or(append(failure, FailureRejected)...)}
}

func refuse(reason string) result {
	return result{outcome: refused, reason: reason, failure: FailureRefused}
}

func unsure(reason string) result { return result{reason: reason, failure: FailureNoAnswer} }

// forAll is the result of each message in a request that has one answer.
func forAll(ds []Delivery, r result) []result { return slices.Repeat([]result{r}, len(ds)) }

// first sends one message in the way of [provider.many].
func first(many func(ctx context.Context, api api, ds []Delivery) []result) func(context.Context, api, Delivery) result {
	return func(ctx context.Context, api api, d Delivery) result { return many(ctx, api, []Delivery{d})[0] }
}

// entryOf finds the entry of an answer that is about d. The only message of a
// request gets the first entry. It returns nil when there is none.
func entryOf[E any](ds []Delivery, d Delivery, entries []E, about func(E) bool) *E {
	if len(ds) == 1 {
		about = func(E) bool { return true }
	}
	if i := slices.IndexFunc(entries, about); i >= 0 {
		return &entries[i]
	}

	return nil
}

// isTo says whether a provider's way to write a number means d's.
func isTo(number scalar, d Delivery) bool { return strings.HasSuffix(string(number), d.To[1:]) }

// destinations joins the numbers of a request with commas.
func destinations(ds []Delivery) string {
	numbers := make([]string, len(ds))
	for i, d := range ds {
		numbers[i] = d.To
	}

	return strings.Join(numbers, ",")
}

// repeated is what the answer to a repeated request means for the message. The
// provider can refuse the second request and still have sent the first.
func repeated(r result) result {
	if r.outcome == rejected {
		return unsure(r.reason)
	}

	return r
}

// provider describes one provider's API. A new one needs its own file, a line in
// init, and a name in config.go.
type provider struct {
	name string
	// custom sends the messages of a provider that this package doesn't have. The
	// other fields are then empty.
	custom Provider
	url    string
	// key ends the name of the variable that has the key.
	key             string
	username        bool
	numericSender   bool
	numericTemplate bool
	// needsSender says whether text needs the sender.
	needsSender         bool
	templatesNeedSender bool
	// positional says whether a template's values go by their order, without names.
	positional bool
	// text is nil when the provider sends only templates.
	text func(ctx context.Context, api api, d Delivery) result
	// template is nil when the provider has no templates.
	template func(ctx context.Context, api api, d Delivery) result
	// many sends one text to up to atOnce numbers in one request, and returns a
	// result for each. It is nil when the provider can't, or when it has one ID for
	// all of them, which no delivery report can be asked with.
	many   func(ctx context.Context, api api, ds []Delivery) []result
	atOnce int
	// confirm asks what became of a message whose answer is missing. It is nil
	// when the provider can't tell.
	confirm func(ctx context.Context, api api, d Delivery) result

	// schedules says whether text can wait at the provider until [Delivery.At].
	schedules bool

	// status asks what became of a message. It is nil when the provider can't
	// tell, or its documentation doesn't say what the answer means. So are credit
	// and received.
	status   func(ctx context.Context, api api, id string) (DeliveryStatus, *result)
	credit   func(ctx context.Context, api api) (Balance, *result)
	received func(ctx context.Context, api api) ([]ReceivedMessage, *result)

	// call makes a voice call. It is nil when the provider has none.
	call func(ctx context.Context, api api, d Delivery) result
	// callURL is the address for calls, when it isn't url.
	callURL string
	// callsWithTemplates says whether a call can read a template.
	callsWithTemplates bool
	// callsReadCodes says whether a call reads only a code, and no other text.
	callsReadCodes bool
}

// cannotCall says why the provider can't make this call. It is empty when it can.
func (p provider) cannotCall(d Delivery) string {
	if p.custom != nil {
		if _, ok := p.custom.(Caller); !ok && p.name != Fake {
			return p.name + " has no voice calls"
		}

		return ""
	}
	switch {
	case p.call == nil:
		return p.name + " has no voice calls"
	case d.Template == "" && p.text == nil:
		return p.name + " sends only templates"
	case d.Template != "" && !p.callsWithTemplates:
		return p.name + " can't read a template in a call, so give the template a text for it"
	case d.Template == "" && p.callsReadCodes && !isNumber(d.Text):
		return p.name + " reads only a code in a call, so the text must have only digits"
	}

	return ""
}

// cannotWait says why the provider can't keep this message until its time. It is
// empty when it can.
func (p provider) cannotWait(d Delivery) string {
	switch {
	case p.name == Fake:
		return ""
	case !p.schedules:
		return p.name + " can't send at a later time"
	case d.Template != "":
		return p.name + " can't send a template at a later time, so give the template a text for it"
	}

	return ""
}

var providers map[string]provider

func init() {
	providers = map[string]provider{}
	for _, p := range []provider{
		kavenegar, smsir, melipayamak, farapayamak, farazsms, payamresan, niksms, ghasedak, magfa, ippanel, asanak, amoot,
		msgway, najva, mediana, raygansms,
	} {
		providers[p.name] = p
	}
}

// api makes the requests of one provider's account.
type api struct {
	Account
	client *httpclient.Client
}

func (p provider) api(cfg *Config, call bool) api {
	account := cfg.account(p.name)
	if account.URL == "" {
		account.URL = p.url
		if call && p.callURL != "" {
			account.URL = p.callURL
		}
	}
	account.URL = strings.TrimSuffix(account.URL, "/")

	return api{
		Account: account,
		client: httpclient.Timeout(cfg.Timeout).RedactURL().AcceptJSON().
			CheckRedirect(func(*http.Request, []*http.Request) error { return http.ErrUseLastResponse }),
	}
}

func (a api) header(name, value string) api {
	a.client = a.client.Header(name, value)

	return a
}

func (a api) basicAuth() api {
	a.client = a.client.BasicAuth(a.Username, a.Key)

	return a
}

// json posts body and reads the answer as a T. When there is no such answer, it
// returns what that means for the message.
func (a api) json[T any](ctx context.Context, path string, body any) (T, int, *result) {
	return request[T](ctx, a.client.JSON(body).Post, a.URL+path)
}

func (a api) form[T any](ctx context.Context, path string, values url.Values) (T, int, *result) {
	return request[T](ctx, a.client.Form(values).Post, a.URL+path)
}

func (a api) get[T any](ctx context.Context, path string) (T, int, *result) {
	return request[T](ctx, a.client.Get, a.URL+path)
}

func request[T any](ctx context.Context, send func(context.Context, string) (*httpclient.Response, error), url string) (T, int, *result) {
	var answer T
	res, failure := exchange(ctx, send, url)
	if failure != nil {
		return answer, 0, failure
	}
	if err := json.Unmarshal(res.Body, &answer, json.MatchCaseInsensitiveNames(true)); err != nil {
		failure := fromStatus(res.Status)

		return answer, res.Status, &failure
	}

	return answer, res.Status, nil
}

// exchange makes a request. When there is no answer, it returns what that means
// for the message.
func exchange(ctx context.Context, send func(context.Context, string) (*httpclient.Response, error), url string) (*httpclient.Response, *result) {
	// A request that never got a connection can't have reached the provider.
	var connected atomic.Bool
	ctx = httptrace.WithClientTrace(ctx, &httptrace.ClientTrace{
		GotConn: func(httptrace.GotConnInfo) { connected.Store(true) },
	})

	res, err := send(ctx, url)
	if err != nil {
		failure := unsure("the connection broke before the provider answered")
		connection, isConnection := errors.AsType[*httpclient.ConnectionError](err)
		switch {
		case !isConnection:
			failure = reject("the request couldn't be made")
		case !connected.Load():
			failure = reject("couldn't connect to the provider", FailureUnreachable)
		case connection.Timeout():
			failure = unsure("the provider didn't answer in time")
		}

		return nil, &failure
	}

	return res, nil
}

// fromStatus is what an answer means when only its status can be read.
func fromStatus(status int) result {
	reason := "the provider answered with HTTP " + strconv.Itoa(status)
	switch {
	case status < 300:
		return unsure(reason + " and something that this package can't read")
	case status == http.StatusRequestTimeout, status >= 500 && status != http.StatusServiceUnavailable:
		return unsure(reason)
	default:
		return reject(reason, httpFailures[status])
	}
}

// httpFailures are the kinds of failure that HTTP's statuses mean, also for the
// providers whose codes are those.
var httpFailures = map[int]Failure{
	http.StatusUnauthorized:       FailureInvalidKey,
	http.StatusTooManyRequests:    FailureRateLimited,
	http.StatusServiceUnavailable: FailureUnreachable,
}

// scalar reads a string or a number, because the providers mix them. Anything else
// is no answer, so it is empty.
type scalar string

// UnmarshalJSON implements [json.Unmarshaler].
func (s *scalar) UnmarshalJSON(data []byte) error {
	var text string
	switch data[0] {
	case '"':
		if err := json.Unmarshal(data, &text); err != nil {
			return err
		}
	case '-', '0', '1', '2', '3', '4', '5', '6', '7', '8', '9':
		text = string(data)
	}
	*s = scalar(text)

	return nil
}

// answered describes a provider's own message and code.
func answered(message, code string) string {
	message = strings.Join(strings.Fields(message), " ")
	if runes := []rune(message); len(runes) > 200 {
		message = string(runes[:200]) + "…"
	}
	if message == "" {
		return "code " + code
	}

	return message + " (code " + code + ")"
}

// number returns a setting that check already found to be a number.
func number(text string) int64 {
	n, _ := strconv.ParseInt(text, 10, 64)

	return n
}
