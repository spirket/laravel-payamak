package payamak_test

import (
	"context"
	"errors"
	"strings"
	"testing"
	"time"

	"github.com/spirket/laravel-payamak"
	"github.com/spirket/laravel-payamak/payamaktest"
	"go.laravel.com"
	"go.laravel.com/config"
	"go.laravel.com/db"
	"go.laravel.com/db/sqlite"
	"go.laravel.com/laraveltest"
	"go.laravel.com/notification"
)

type env = map[string]string

func boot(t *testing.T, vars env, options laravel.Options, configure ...func(cfg *payamak.Config)) *laraveltest.Client {
	t.Helper()
	options.Packages = []laravel.Package{payamak.New(configure...)}
	options.Drivers = []db.Driver{sqlite.Driver}
	for name, value := range (env{"DATABASE_URL": "sqlite://:memory:"}) {
		if _, ok := vars[name]; !ok {
			vars[name] = value
		}
	}

	return laraveltest.New(t, options, laraveltest.Env(vars), laraveltest.RefreshDatabase)
}

type user struct{ mobile string }

func (u user) SMSNumber() string { return u.mobile }

type orderSent struct{ message payamak.Message }

func (n orderSent) Messages(context.Context, user) (notification.Messages, error) {
	return notification.Messages{Channels: []any{n.message}}, nil
}

type row struct {
	To, Status                                        string
	Text, Template, Vars, Provider, ProviderID, Error *string
}

func rows(t *testing.T, client *laraveltest.Client) []row {
	t.Helper()
	rows, err := db.Table("payamak_messages").OrderBy("id").Get[row](client.Context())
	if err != nil {
		t.Fatal(err)
	}

	return rows
}

func TestTheFakeProviderFillsTheInbox(t *testing.T) {
	client := boot(t, env{"PAYAMAK_INBOX": "true"}, laravel.Options{})
	client.Get("/payamak").AssertOK().AssertSee("No messages yet")

	receipt, err := payamak.To("۰۹۱۲ ۱۲۳ ۴۵۶۷").Send(client.Context(), "سلام <b>علی</b>")
	if err != nil || receipt.Provider != payamak.Fake || receipt.ID == "" {
		t.Fatalf("got %+v and %v", receipt, err)
	}
	if _, err := payamak.To("09351234567").Template(client.Context(), "login", payamak.Vars{"code": "4821"}); err != nil {
		t.Fatal(err)
	}

	client.Get("/payamak").AssertOK().AssertSee("09121234567").AssertSee("سلام <b>علی</b>").
		AssertSee("login").AssertSee("4821").AssertHeader("Cache-Control", "no-store")
}

func TestTheInboxIsOffOutsideTheLocalEnvironment(t *testing.T) {
	boot(t, env{}, laravel.Options{}).Get("/payamak").AssertNotFound()
}

func TestTheFakeProviderCanFail(t *testing.T) {
	client := boot(t, env{"PAYAMAK_FAKE_RESULT": "failed"}, laravel.Options{})
	_, err := payamak.To("09121234567").Send(client.Context(), "سلام")
	if failed, ok := errors.AsType[*payamak.FailedError](err); !ok || failed.Permanent() {
		t.Errorf("got %v", err)
	}

	client = boot(t, env{"PAYAMAK_FAKE_RESULT": "unconfirmed"}, laravel.Options{})
	_, err = payamak.To("09121234567").Send(client.Context(), "سلام")
	if unconfirmed, ok := errors.AsType[*payamak.UnconfirmedError](err); !ok || !unconfirmed.Permanent() {
		t.Errorf("got %v", err)
	}
	if got := rows(t, client); len(got) != 1 || got[0].Status != "unconfirmed" || got[0].Error == nil {
		t.Errorf("stored %+v", got)
	}
}

func TestStoringIsOffForRealProvidersUntilItIsTurnedOn(t *testing.T) {
	custom := func(cfg *payamak.Config) {
		cfg.Providers = map[string]payamak.Provider{
			"mypanel": payamak.ProviderFunc(func(_ context.Context, d payamak.Delivery) (string, error) {
				return "g-" + d.To + "-" + d.Text, nil
			}),
		}
		cfg.Provider = "mypanel"
	}
	for stored, vars := range map[int]env{0: {"PAYAMAK_PROVIDER": "mypanel"}, 1: {"PAYAMAK_PROVIDER": "mypanel", "PAYAMAK_STORE": "true"}} {
		client := boot(t, vars, laravel.Options{}, custom)
		receipt, err := payamak.To("09121234567").Send(client.Context(), "hi")
		if err != nil || receipt != (payamak.Receipt{Provider: "mypanel", ID: "g-09121234567-hi"}) {
			t.Fatalf("got %+v and %v", receipt, err)
		}
		if got := rows(t, client); len(got) != stored {
			t.Errorf("stored %d messages, not %d", len(got), stored)
		}
	}
}

func TestAMissingTableDoesNotFailAMessage(t *testing.T) {
	for name, vars := range map[string]env{"no table": {"DATABASE_URL": "sqlite://:memory:"}, "no database": {}} {
		client := laraveltest.New(t, laravel.Options{
			Packages: []laravel.Package{payamak.New()},
			Drivers:  []db.Driver{sqlite.Driver},
		}, laraveltest.Env(vars))
		if _, err := payamak.To("09121234567").Send(client.Context(), "سلام"); err != nil {
			t.Errorf("%s: %v", name, err)
		}
	}
}

func TestEvents(t *testing.T) {
	var sent []payamak.MessageSent
	var failed []payamak.MessageFailed
	listeners := laravel.Options{Listeners: []laravel.Listener{
		laravel.Listen(func(_ context.Context, e payamak.MessageSent) error {
			sent = append(sent, e)
			return errors.New("a listener's mistake doesn't fail the message")
		}),
		laravel.Listen(func(_ context.Context, e payamak.MessageFailed) error {
			failed = append(failed, e)
			return nil
		}),
	}}
	client := boot(t, env{}, listeners)
	if _, err := payamak.To("09121234567").Send(client.Context(), "سلام"); err != nil {
		t.Fatal(err)
	}
	client = boot(t, env{"PAYAMAK_FAKE_RESULT": "failed"}, listeners)
	payamak.To("09121234567").Send(client.Context(), "سلام")

	if len(sent) != 1 || sent[0].To != "09121234567" || sent[0].Message.Text != "سلام" || sent[0].Receipt.Provider != payamak.Fake {
		t.Errorf("sent %+v", sent)
	}
	if len(failed) != 1 || failed[0].Err == nil {
		t.Errorf("failed %+v", failed)
	}
}

func withFailover(cfg *payamak.Config) {
	cfg.Provider, cfg.Failover = payamak.Kavenegar, []string{payamak.SMSIR}
	cfg.Accounts[payamak.Kavenegar].Key, cfg.Accounts[payamak.SMSIR].Key = "key", "key"
}

func TestTheTestFakeGoesThroughFailover(t *testing.T) {
	client := boot(t, env{}, laravel.Options{}, withFailover)
	sms := payamaktest.New(t, client)
	sms.AssertNothingSent()
	send := func() error {
		_, err := payamak.To("09121234567").Send(client.Context(), "سلام")
		return err
	}

	if err := send(); err != nil {
		t.Fatal(err)
	}
	sms.Fail(payamak.Kavenegar)
	if err := send(); err != nil {
		t.Fatal(err)
	}
	if got := sms.Sent(); len(got) != 2 || got[0].Provider != payamak.Kavenegar || got[1].Provider != payamak.SMSIR {
		t.Errorf("sent %+v", got)
	}

	sms.Work().LoseAnswer(payamak.Kavenegar)
	if _, ok := errors.AsType[*payamak.UnconfirmedError](send()); !ok {
		t.Error("a lost answer should be unconfirmed")
	}
	sms.Work().Refuse()
	if failed, ok := errors.AsType[*payamak.FailedError](send()); !ok || !failed.Recipient || !failed.Permanent() || len(failed.Attempts) != 1 {
		t.Error("a refused number should stop failover")
	}
	sms.Work().Fail()
	if failed, ok := errors.AsType[*payamak.FailedError](send()); !ok || len(failed.Attempts) != 2 {
		t.Error("both providers should fail")
	}
	sms.AssertSentCount(2)
	sms.AssertSent(func(sent payamaktest.Sent) bool { return sent.To == "09121234567" && sent.Message.Text == "سلام" })
}

func TestAMessageCanChooseItsProviders(t *testing.T) {
	client := boot(t, env{}, laravel.Options{}, withFailover)
	sms := payamaktest.New(t, client)
	sms.Fail(payamak.Kavenegar)

	if _, err := payamak.To("09121234567").Failover().Send(client.Context(), "a"); err == nil {
		t.Error("failover should be off for this message")
	}
	if _, err := payamak.To("09121234567").Via(payamak.SMSIR).Send(client.Context(), "b"); err != nil {
		t.Error(err)
	}
	if _, err := payamak.To("09121234567").Via(payamak.NikSMS).Send(client.Context(), "c"); err == nil || !strings.Contains(err.Error(), "NIKSMS_PASSWORD") {
		t.Errorf("got %v", err)
	}
	sms.AssertSentCount(1)
}

func TestNotifications(t *testing.T) {
	client := boot(t, env{}, laravel.Options{}, withFailover)
	sms := payamaktest.New(t, client)
	ctx := client.Context()

	if err := notification.Send(ctx, orderSent{payamak.Message{Text: "ارسال شد", Provider: payamak.SMSIR}}, user{"09121234567"}, user{}); err != nil {
		t.Fatal(err)
	}
	if err := notification.Queue(ctx, orderSent{payamak.Message{Text: "در راه"}}, user{"09351234567"}); err != nil {
		t.Fatal(err)
	}
	if err := notification.Send(ctx, orderSent{}, user{"09121234567"}); err == nil {
		t.Error("an empty message should fail")
	}

	got := sms.Sent()
	if len(got) != 2 || got[0].Provider != payamak.SMSIR || got[1].Message.Text != "در راه" || got[1].Message.ID == 0 {
		t.Errorf("sent %+v", got)
	}
}

func TestWrongMessagesNeverReachAProvider(t *testing.T) {
	client := boot(t, env{}, laravel.Options{}, withFailover, func(cfg *payamak.Config) {
		cfg.Templates = map[string]map[string]payamak.Template{
			"order": {payamak.Kavenegar: {ID: "order"}, payamak.SMSIR: {ID: "12", Params: []string{"NAME=name"}}},
			"nik":   {payamak.NikSMS: {Text: "{code}"}},
			"text":  {payamak.Kavenegar: {Text: "{name} {code}"}},
		}
	})
	sms := payamaktest.New(t, client)
	ctx := client.Context()
	template := func(name string, vars payamak.Vars) error {
		_, err := payamak.To("09121234567").Template(ctx, name, vars)
		return err
	}
	_, number := payamak.To("02188776655").Send(ctx, "سلام")
	_, empty := payamak.To("09121234567").Send(ctx, "  ")
	for want, err := range map[string]error{
		"isn't an Iranian mobile number": number,
		"has no text":                    empty,
		"list them in order":             template("order", payamak.Vars{"name": "a", "number": "b"}),
		`needs the variable "name"`:      template("order", payamak.Vars{"number": "b"}),
		"has no version for":             template("nik", payamak.Vars{"code": "1"}),
		`needs the variable "code"`:      template("text", payamak.Vars{"name": "a"}),
	} {
		if invalid, ok := errors.AsType[*payamak.InvalidError](err); !ok || !strings.Contains(invalid.Reason, want) {
			t.Errorf("got %v, want %q", err, want)
		}
	}
	sms.AssertNothingSent()

	if err := template("text", payamak.Vars{"name": "{code}", "code": "1"}); err != nil {
		t.Error(err)
	}
}

func TestWrongSettingsStopTheApplication(t *testing.T) {
	for want, vars := range map[string]env{
		`no provider "kavengar"`:        {"PAYAMAK_PROVIDER": "kavengar"},
		"needs KAVENEGAR_API_KEY":       {"PAYAMAK_PROVIDER": "kavenegar"},
		"needs MELIPAYAMAK_USERNAME":    {"PAYAMAK_PROVIDER": "melipayamak", "MELIPAYAMAK_API_KEY": "a"},
		"SMSIR_SENDER":                  {"PAYAMAK_PROVIDER": "smsir", "SMSIR_API_KEY": "a", "SMSIR_SENDER": "+98"},
		"needs SMSIR_API_KEY":           {"PAYAMAK_FAILOVER": "smsir"},
		"failover can't use fake":       {"PAYAMAK_FAILOVER": "fake"},
		"PAYAMAK_TIMEOUT must be":       {"PAYAMAK_TIMEOUT": "0"},
		"PAYAMAK_FAKE_RESULT is \"no\"": {"PAYAMAK_FAKE_RESULT": "no"},
	} {
		vars["APP_ENV"] = "testing"
		_, err := laravel.New(laravel.Options{Env: config.NewEnv(vars), Packages: []laravel.Package{payamak.New()}})
		if err == nil || !strings.Contains(err.Error(), want) {
			t.Errorf("got %v, want %q", err, want)
		}
	}

	for want, templates := range map[string]map[string]payamak.Template{
		"isn't a provider":       {"kavengar": {ID: "a"}},
		"must be a number":       {payamak.SMSIR: {ID: "login"}},
		"has no templates":       {payamak.NikSMS: {ID: "login"}},
		"sends only templates":   {payamak.MsgWay: {Text: "{code}"}},
		"either an ID or a text": {payamak.Kavenegar: {}},
	} {
		_, err := laravel.New(laravel.Options{Env: config.NewEnv(env{}), Packages: []laravel.Package{payamak.New(func(cfg *payamak.Config) {
			cfg.Templates = map[string]map[string]payamak.Template{"login": templates}
		})}})
		if err == nil || !strings.Contains(err.Error(), want) {
			t.Errorf("got %v, want %q", err, want)
		}
	}
}

// caller is a provider of the application's own that makes calls.
type caller struct{ payamak.ProviderFunc }

func (caller) Call(_ context.Context, d payamak.Delivery) (string, error) {
	return "call-" + d.Text, nil
}

func TestCalls(t *testing.T) {
	ctx := boot(t, env{"PAYAMAK_INBOX": "true"}, laravel.Options{})
	if _, err := payamak.To("09121234567").Call(ctx.Context(), "کد شما ۴۸۲۱"); err != nil {
		t.Fatal(err)
	}
	ctx.Get("/payamak").AssertOK().AssertSee("voice call")

	client := boot(t, env{}, laravel.Options{}, withFailover, func(cfg *payamak.Config) {
		text := payamak.ProviderFunc(func(context.Context, payamak.Delivery) (string, error) { return "text", nil })
		cfg.Providers = map[string]payamak.Provider{"texts": text, "calls": caller{text}}
		cfg.Accounts[payamak.FarazSMS].Key = "key"
	})
	receipt, err := payamak.To("09121234567").Via("texts").Failover("calls").Call(client.Context(), "hi")
	if err != nil || receipt != (payamak.Receipt{Provider: "calls", ID: "call-hi"}) {
		t.Errorf("got %+v and %v", receipt, err)
	}

	sms := payamaktest.New(t, client)
	_, err = payamak.To("09121234567").Via(payamak.SMSIR).Failover(payamak.FarazSMS, "texts").Call(client.Context(), "سلام")
	if invalid, ok := errors.AsType[*payamak.InvalidError](err); !ok || !strings.Contains(invalid.Reason, "smsir has no voice calls; farazsms reads only a code in a call, so the text must have only digits; texts has no voice calls") {
		t.Errorf("got %v", err)
	}
	if _, err := payamak.To("09121234567").CallTemplate(client.Context(), "login", payamak.Vars{"code": "1234"}); err != nil {
		t.Error(err)
	}
	sms.AssertSentCount(1)
	sms.AssertSent(func(sent payamaktest.Sent) bool { return sent.Provider == payamak.Kavenegar && sent.Message.Voice })
}

func TestTheApplicationCanFindTemplates(t *testing.T) {
	var broken error
	client := boot(t, env{}, laravel.Options{}, withFailover, func(cfg *payamak.Config) {
		cfg.Templates = map[string]map[string]payamak.Template{
			"login": {payamak.Kavenegar: {Text: "settings {code}"}},
			"order": {payamak.Kavenegar: {Text: "settings {code}"}},
		}
		cfg.FindTemplate = func(_ context.Context, name string) (map[string]payamak.Template, error) {
			switch name {
			case "login":
				return map[string]payamak.Template{payamak.SMSIR: {Text: "table {code}"}}, broken
			case "wrong":
				return map[string]payamak.Template{payamak.SMSIR: {ID: "letters"}}, nil
			default:
				return nil, nil
			}
		}
	})
	sms := payamaktest.New(t, client)
	send := func(name string) (payamak.Receipt, error) {
		return payamak.To("09121234567").Template(client.Context(), name, payamak.Vars{"code": "1"})
	}

	for name, provider := range map[string]string{"login": payamak.SMSIR, "order": payamak.Kavenegar, "its-own-name": payamak.Kavenegar} {
		if receipt, err := send(name); err != nil || receipt.Provider != provider {
			t.Errorf("%s: got %+v and %v, not %s", name, receipt, err, provider)
		}
	}
	if _, err := send("wrong"); err == nil || !strings.Contains(err.Error(), "must be a number") {
		t.Errorf("got %v", err)
	}
	broken = errors.New("the database is down")
	if _, err := send("login"); !errors.Is(err, broken) {
		t.Errorf("got %v", err)
	}
	sms.AssertSentCount(3)
}

func accounts() env {
	return env{
		"KAVENEGAR_API_KEY": "a", "SMSIR_API_KEY": "b", "MEDIANA_API_KEY": "c", "AMOOT_API_KEY": "d",
		"MAGFA_USERNAME": "e", "MAGFA_PASSWORD": "f",
	}
}

func TestATextCanWait(t *testing.T) {
	client := boot(t, accounts(), laravel.Options{})
	sms := payamaktest.New(t, client)
	at := time.Now().Add(time.Hour)

	if _, err := payamak.To("09121234567").Via("mediana").Failover("smsir").At(at).Send(client.Context(), "سلام"); err != nil {
		t.Fatal(err)
	}
	sms.AssertSent(func(sent payamaktest.Sent) bool { return sent.Provider == "smsir" && sent.At.Equal(at) })

	pending := payamak.To("09121234567").Via("magfa").Failover()
	for name, send := range map[string]func() (payamak.Receipt, error){
		"no provider can send this message later: magfa can't send at a later time": func() (payamak.Receipt, error) {
			return pending.At(at).Send(client.Context(), "سلام")
		},
		"no provider can send this message later: smsir can't send a template at a later time, so give the template a text for it": func() (payamak.Receipt, error) {
			return pending.Via("smsir").At(at).Template(client.Context(), "123", nil)
		},
		"the time of the message is in the past": func() (payamak.Receipt, error) {
			return pending.At(time.Now().Add(-time.Minute)).Send(client.Context(), "سلام")
		},
		"a call can't wait for a time": func() (payamak.Receipt, error) {
			return pending.At(at).Call(client.Context(), "1234")
		},
	} {
		if _, err := send(); err == nil || err.Error() != "payamak: "+name {
			t.Errorf("got %v, not %q", err, name)
		}
	}
	sms.AssertSentCount(1)
}

func TestQuestions(t *testing.T) {
	client := boot(t, accounts(), laravel.Options{})
	ctx := client.Context()
	receipt := payamak.Receipt{Provider: payamak.Kavenegar, ID: "1"}

	// The fake provider answers without a test's fake.
	if status, err := payamak.Status(ctx, payamak.Receipt{Provider: payamak.Fake, ID: "1"}); err != nil || status != payamak.DeliveryDelivered {
		t.Errorf("got %q and %v", status, err)
	}
	var invalid *payamak.InvalidError
	if _, err := payamak.Status(ctx, payamak.Receipt{Provider: payamak.Amoot, ID: "1"}); !errors.As(err, &invalid) || invalid.Reason != "this package can't ask amoot for delivery reports" {
		t.Errorf("got %v", err)
	}
	if _, err := payamak.Credit(ctx, "nobody"); !errors.As(err, &invalid) {
		t.Errorf("got %v", err)
	}

	sms := payamaktest.New(t, client).
		Report(payamak.DeliveryBlocked).
		Credit(payamak.Balance{Amount: 5000, Unit: "rial"}).
		Receive(payamak.ReceivedMessage{From: "09351234567", Text: "لغو"})
	if status, err := payamak.Status(ctx, receipt); err != nil || status != payamak.DeliveryBlocked {
		t.Errorf("got %q and %v", status, err)
	}
	if balance, err := payamak.Credit(ctx, payamak.Kavenegar); err != nil || balance.Amount != 5000 {
		t.Errorf("got %+v and %v", balance, err)
	}
	for _, count := range []int{1, 0} {
		if messages, err := payamak.Received(ctx, payamak.Kavenegar); err != nil || len(messages) != count {
			t.Errorf("got %+v and %v, not %d messages", messages, err, count)
		}
	}
	sms.Fail(payamak.Kavenegar)
	var failed *payamak.RequestError
	if _, err := payamak.Status(ctx, receipt); !errors.As(err, &failed) || failed.Provider != payamak.Kavenegar {
		t.Errorf("got %v", err)
	}
}
