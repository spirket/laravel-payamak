package payamak

import (
	"cmp"
	"context"
	"encoding/json/v2"
	"errors"
	"fmt"
	"io"
	"net"
	"net/http"
	"net/http/httptest"
	"net/url"
	"os"
	"reflect"
	"strings"
	"sync/atomic"
	"testing"
	"time"

	"go.laravel.com"
	"go.laravel.com/laraveltest"
)

// contract is testdata/cases.json, which the Rust and PHP packages test too.
type contract struct {
	ID       int64
	To, Text string
	Accounts map[string]Account
	// Templates are Config.Templates.
	Templates map[string]map[string]Template
	Numbers   struct {
		Valid   map[string]string
		Invalid []string
	}
	Cases []contractCase
}

type contractCase struct {
	Name            string
	Providers       []string
	Template        string
	Vars            Vars
	AllowDuplicates bool
	Voice           bool
	// At is a Unix time.
	At int64
	// Each has the numbers of a text that goes to many. Their IDs count up from
	// the contract's ID.
	Each []string
	// Ask is a question in place of a message: status, credit, or received.
	Ask string
	// ID is the message that Ask is about.
	ID          string
	Unreachable []string
	Exchanges   []struct {
		// Method is POST when it is empty.
		Method  string
		URL     string
		Query   map[string]string
		Headers map[string]string
		Form    map[string]string
		JSON    any
		Status  int
		Body    any
		// Lost means that the provider got the request and never answered.
		Lost bool
	}
	Result struct {
		contractOutcome
		// Each has the results for Each, in order.
		Each []contractOutcome
		// These are for Ask.
		Status   DeliveryStatus
		Balance  *Balance
		Received []contractReceived
		Error    string
		Failure  Failure
	}
}

type contractOutcome struct {
	Sent        *Receipt
	Failed      []Attempt
	Unconfirmed []Attempt
	Recipient   bool
}

func (want contractOutcome) check(t *testing.T, receipt Receipt, err error) {
	t.Helper()
	switch {
	case want.Sent != nil:
		if err != nil || receipt != *want.Sent {
			t.Errorf("got %+v and the error %v, not %+v", receipt, err, *want.Sent)
		}
	case want.Unconfirmed != nil:
		unconfirmed, ok := errors.AsType[*UnconfirmedError](err)
		if !ok || !reflect.DeepEqual(unconfirmed.Attempts, want.Unconfirmed) {
			t.Errorf("got the error %v, not unconfirmed %+v", err, want.Unconfirmed)
		}
	default:
		failed, ok := errors.AsType[*FailedError](err)
		if !ok || !reflect.DeepEqual(failed.Attempts, want.Failed) || failed.Recipient != want.Recipient {
			t.Errorf("got the error %v, not failed %+v", err, want.Failed)
		}
	}
}

type contractReceived struct {
	ID, From, To, Text string
	// At is a Unix time.
	At int64
}

func readContract(t *testing.T) contract {
	t.Helper()
	data, err := os.ReadFile("testdata/cases.json")
	if err != nil {
		t.Fatal(err)
	}
	var c contract
	if err := json.Unmarshal(data, &c, json.MatchCaseInsensitiveNames(true)); err != nil {
		t.Fatal(err)
	}

	return c
}

func (c contract) config() Config {
	accounts := map[string]*Account{}
	for name, account := range c.Accounts {
		accounts[name] = &account
	}

	return Config{
		Provider: Fake, FakeResult: "sent", Timeout: 10 * time.Second, Templates: c.Templates, Accounts: accounts,
	}
}

func boot(t *testing.T, cfg Config, with ...laraveltest.Option) *laraveltest.Client {
	t.Helper()

	return laraveltest.New(t, laravel.Options{Packages: []laravel.Package{
		New(func(c *Config) { *c = cfg }),
	}}, with...)
}

func TestProvidersAndFailover(t *testing.T) {
	contract := readContract(t)
	for _, c := range contract.Cases {
		t.Run(c.Name, func(t *testing.T) {
			t.Parallel()
			var requests atomic.Int64
			bases := map[string]string{}
			for name, p := range providers {
				bases[name] = p.url
				if c.Voice {
					bases[name] = cmp.Or(p.callURL, p.url)
				}
			}
			server := httptest.NewServer(http.HandlerFunc(func(w http.ResponseWriter, r *http.Request) {
				next := int(requests.Add(1))
				if next > len(c.Exchanges) {
					t.Errorf("one request too many: %s", r.URL)
					return
				}
				exchange := c.Exchanges[next-1]

				_, path, _ := strings.Cut(r.URL.Path[1:], "/")
				if got := bases[strings.Split(r.URL.Path, "/")[1]] + "/" + path; got != exchange.URL || r.Method != cmp.Or(exchange.Method, http.MethodPost) {
					t.Errorf("request %d is %s %s, not %s %s", next, r.Method, got, exchange.Method, exchange.URL)
				}
				if got := r.URL.Query(); !reflect.DeepEqual(got, formOf(exchange.Query)) {
					t.Errorf("the query is %v, not %v", got, exchange.Query)
				}
				for name, value := range exchange.Headers {
					if got := r.Header.Get(name); got != value {
						t.Errorf("the header %s is %q, not %q", name, got, value)
					}
				}
				body, _ := io.ReadAll(r.Body)
				switch {
				case exchange.JSON == nil:
					if got, _ := url.ParseQuery(string(body)); !reflect.DeepEqual(got, formOf(exchange.Form)) {
						t.Errorf("the form is %v, not %v", got, exchange.Form)
					}
				default:
					var got any
					if err := json.Unmarshal(body, &got); err != nil || !reflect.DeepEqual(got, exchange.JSON) {
						t.Errorf("the body is %s, not %v", body, exchange.JSON)
					}
				}

				if exchange.Lost {
					<-r.Context().Done()
					return
				}
				w.WriteHeader(exchange.Status)
				if text, ok := exchange.Body.(string); ok {
					fmt.Fprint(w, text)
				} else {
					json.MarshalWrite(w, exchange.Body)
				}
			}))
			defer server.Close()

			cfg := contract.config()
			cfg.Timeout = 300 * time.Millisecond
			cfg.Provider, cfg.Failover = c.Providers[0], c.Providers[1:]
			for name, account := range cfg.Accounts {
				account.URL = server.URL + "/" + name
			}
			for _, name := range c.Unreachable {
				cfg.Accounts[name].URL = closedPort(t)
			}

			message := Message{ID: contract.ID, Text: contract.Text, Voice: c.Voice}
			if c.Template != "" {
				message = Message{ID: contract.ID, Template: c.Template, Vars: c.Vars, Voice: c.Voice}
			}
			ctx := boot(t, cfg).Context()
			if c.Ask != "" {
				checkAnswer(ctx, t, c)
				if next := int(requests.Load()); next != len(c.Exchanges) {
					t.Errorf("%d requests were made, not %d", next, len(c.Exchanges))
				}

				return
			}
			pending := To(contract.To).AllowDuplicates(c.AllowDuplicates)
			if c.At != 0 {
				pending = pending.At(time.Unix(c.At, 0))
			}
			if c.Each != nil {
				pending.to = c.Each
				results, err := pending.deliverEach(ctx, message)
				if err != nil || len(results) != len(c.Result.Each) {
					t.Fatalf("got %+v and the error %v", results, err)
				}
				for i, want := range c.Result.Each {
					want.check(t, results[i].Receipt, results[i].Err)
				}
			} else {
				receipt, err := pending.deliver(ctx, message)
				c.Result.check(t, receipt, err)
			}
			if next := int(requests.Load()); next != len(c.Exchanges) {
				t.Errorf("%d requests were made, not %d", next, len(c.Exchanges))
			}
		})
	}
}

func checkAnswer(ctx context.Context, t *testing.T, c contractCase) {
	t.Helper()
	var got, want any
	var err error
	switch c.Ask {
	case "status":
		want = c.Result.Status
		got, err = Status(ctx, Receipt{Provider: c.Providers[0], ID: c.ID})
	case "credit":
		if c.Result.Balance != nil {
			want = *c.Result.Balance
		}
		got, err = Credit(ctx, c.Providers[0])
	case "received":
		var messages []ReceivedMessage
		messages, err = Received(ctx, c.Providers[0])
		received := []contractReceived{}
		for _, message := range messages {
			received = append(received, contractReceived{message.ID, message.From, message.To, message.Text, message.At.Unix()})
		}
		got, want = received, c.Result.Received
	}

	if c.Result.Error != "" {
		failure, ok := errors.AsType[*RequestError](err)
		if !ok || failure.Reason != c.Result.Error || failure.Provider != c.Providers[0] || failure.Failure != c.Result.Failure {
			t.Errorf("got the error %v, not %q (%s)", err, c.Result.Error, c.Result.Failure)
		}

		return
	}
	if err != nil || !reflect.DeepEqual(got, want) {
		t.Errorf("got %+v and the error %v, not %+v", got, err, want)
	}
}

func formOf(fields map[string]string) url.Values {
	form := url.Values{}
	for name, value := range fields {
		form.Set(name, value)
	}

	return form
}

func closedPort(t *testing.T) string {
	t.Helper()
	listener, err := net.Listen("tcp", "127.0.0.1:0")
	if err != nil {
		t.Fatal(err)
	}
	defer listener.Close()

	return "http://" + listener.Addr().String()
}

func TestNumbers(t *testing.T) {
	contract := readContract(t)
	for number, want := range contract.Numbers.Valid {
		if got, err := normalize(number); err != nil || got != want {
			t.Errorf("normalize(%q) = %q, %v; want %q", number, got, err, want)
		}
	}
	for _, number := range contract.Numbers.Invalid {
		if got, err := normalize(number); err == nil {
			t.Errorf("normalize(%q) = %q, want an error", number, got)
		}
	}
}

func TestCanceledRequestSendsNothing(t *testing.T) {
	cfg := readContract(t).config()
	cfg.Provider = Kavenegar
	cfg.Accounts[Kavenegar].URL = closedPort(t)
	ctx, cancel := context.WithCancel(boot(t, cfg).Context())
	cancel()

	if _, err := To("09121234567").Send(ctx, "سلام"); !errors.Is(err, context.Canceled) {
		t.Errorf("got %v, want context.Canceled", err)
	}
}
