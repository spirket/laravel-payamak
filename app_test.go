package payamak_test

import (
	"bytes"
	"context"
	"encoding/json/v2"
	"errors"
	"fmt"
	"os"
	"path/filepath"
	"reflect"
	"slices"
	"strings"
	"testing"
	"time"

	"github.com/spirket/laravel-payamak"
	"github.com/spirket/laravel-payamak/internal/migrations"
	"github.com/spirket/laravel-payamak/payamaktest"
	"go.laravel.com"
	"go.laravel.com/config"
	"go.laravel.com/db"
	"go.laravel.com/db/sqlite"
	"go.laravel.com/laraveltest"
	"go.laravel.com/notification"
	"go.laravel.com/routing"
	"go.laravel.com/schema"
	"go.laravel.com/web"
)

type env = map[string]string

func boot(t *testing.T, vars env, options laravel.Options, configure ...func(cfg *payamak.Config)) *laraveltest.Client {
	t.Helper()
	options.Packages = []laravel.Package{payamak.New(configure...)}
	options.Drivers = []db.Driver{sqlite.Driver}
	options.Migrations = migrations.All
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

// inbox adds the route that an application adds itself.
func inbox(route *routing.Router, _ *config.Config) { route.Get("/payamak", payamak.Inbox) }

func TestTheInboxAnswersInJSON(t *testing.T) {
	client := boot(t, env{"PAYAMAK_STORE": "true"}, laravel.Options{Routes: laravel.Routes{Web: inbox}})
	client.Get("/payamak").AssertOK().AssertSee(`{"data":[]}`)

	receipt, err := payamak.To("۰۹۱۲ ۱۲۳ ۴۵۶۷").Send(client.Context(), "سلام <b>علی</b>")
	if err != nil || receipt.Provider != payamak.Fake || receipt.ID == "" {
		t.Fatalf("got %+v and %v", receipt, err)
	}
	if _, err := payamak.To("09351234567").CallTemplate(client.Context(), "login", payamak.Vars{"code": "4821"}); err != nil {
		t.Fatal(err)
	}

	answer := client.Get("/payamak").AssertOK().AssertHeader("Cache-Control", "no-store").AssertHeader("Content-Type", "application/json")
	var got struct{ Data []map[string]any }
	if err := json.Unmarshal([]byte(answer.Body), &got, json.MatchCaseInsensitiveNames(true)); err != nil || len(got.Data) != 2 {
		t.Fatalf("got %s and %v", answer.Body, err)
	}
	for i, want := range []map[string]any{
		{
			"id": 2.0, "to": "09351234567", "text": nil, "template": "login", "vars": map[string]any{"code": "4821"},
			"voice": true, "status": "sent", "provider": "fake", "error": nil,
		},
		{
			"id": 1.0, "to": "09121234567", "text": "سلام <b>علی</b>", "template": nil, "vars": nil,
			"voice": false, "status": "sent", "provider": "fake", "provider_id": receipt.ID, "error": nil,
		},
	} {
		for name, value := range want {
			if !reflect.DeepEqual(got.Data[i][name], value) {
				t.Errorf("%s of message %d is %v, not %v", name, i, got.Data[i][name], value)
			}
		}
		at, _ := got.Data[i]["created_at"].(string)
		if _, err := time.Parse("2006-01-02T15:04:05Z", at); err != nil {
			t.Errorf("created_at is %q", at)
		}
	}
}

func TestThePackageAddsNoRouteOrMigration(t *testing.T) {
	client := boot(t, env{"APP_ENV": "local", "PAYAMAK_STORE": "true"}, laravel.Options{})
	client.Get("/payamak").AssertNotFound()

	client = laraveltest.New(t, laravel.Options{
		Packages: []laravel.Package{payamak.New()}, Drivers: []db.Driver{sqlite.Driver},
	}, laraveltest.Env(env{"DATABASE_URL": "sqlite://:memory:"}), laraveltest.RefreshDatabase)
	if exists, err := schema.HasTable(client.Context(), "payamak_messages"); err != nil || exists {
		t.Errorf("the table exists: %v, %v", exists, err)
	}
}

func TestPublishing(t *testing.T) {
	base := t.TempDir()
	client := boot(t, env{"APP_BASE_PATH": base}, laravel.Options{})
	read := func(name string) string {
		t.Helper()
		data, err := os.ReadFile(filepath.Join(base, filepath.FromSlash(name)))
		if err != nil {
			t.Fatal(err)
		}

		return string(data)
	}

	client.Command("payamak:publish views").AssertSuccessful()
	if page, _ := os.ReadFile("inbox.html"); read("resources/views/payamak/inbox.html") != string(page) {
		t.Error("the page isn't a copy")
	}
	client.Command("payamak:publish migrations").AssertSuccessful()
	own, _ := os.ReadFile("internal/migrations/migrations.go")
	entries := string(own[bytes.Index(own, []byte("\t{Name:")):])
	if list := read("database/migrations/migrations.go"); !strings.HasPrefix(list, "// Package migrations") || !strings.HasSuffix(list, entries) {
		t.Errorf("the list is %s", list)
	}

	// The application's own list and files stay as they are.
	const list = "package tables\n\nimport \"go.laravel.com/db\"\n\nvar All = []db.Migration{{Name: \"2026_01_01_000000_a\", Run: a}}\n"
	dir := filepath.Join(base, "database", "migrations")
	voice := filepath.Join(dir, migrations.All[1].Name+".go")
	for name, text := range map[string]string{filepath.Join(dir, "migrations.go"): list, voice: "package tables\n"} {
		if err := os.WriteFile(name, []byte(text), 0o644); err != nil {
			t.Fatal(err)
		}
	}
	if err := os.Remove(filepath.Join(dir, migrations.All[0].Name+".go")); err != nil {
		t.Fatal(err)
	}
	for range 2 {
		client.Command("payamak:publish migrations").AssertSuccessful().AssertErrorOutputContains("already exists")
		if got := read("database/migrations/migrations.go"); !strings.Contains(got, `"2026_01_01_000000_a"`) || strings.Count(got, "Run: ") != 3 {
			t.Errorf("the list is %s", got)
		}
	}
	if got := read("database/migrations/" + migrations.All[0].Name + ".go"); !strings.HasPrefix(got, "package tables\n") {
		t.Errorf("the migration is %s", got)
	}
	if got := read("database/migrations/" + migrations.All[1].Name + ".go"); got != "package tables\n" {
		t.Errorf("the application's file became %s", got)
	}
	client.Command("payamak:publish config").AssertFailed()
}

func TestTheFakeProviderCanFail(t *testing.T) {
	client := boot(t, env{"PAYAMAK_FAKE_RESULT": "failed"}, laravel.Options{})
	_, err := payamak.To("09121234567").Send(client.Context(), "سلام")
	if failed, ok := errors.AsType[*payamak.FailedError](err); !ok || failed.Permanent() {
		t.Errorf("got %v", err)
	}

	client = boot(t, env{"PAYAMAK_FAKE_RESULT": "unconfirmed", "PAYAMAK_STORE": "true"}, laravel.Options{})
	_, err = payamak.To("09121234567").Send(client.Context(), "سلام")
	if unconfirmed, ok := errors.AsType[*payamak.UnconfirmedError](err); !ok || !unconfirmed.Permanent() {
		t.Errorf("got %v", err)
	}
	if got := rows(t, client); len(got) != 1 || got[0].Status != "unconfirmed" || got[0].Error == nil {
		t.Errorf("stored %+v", got)
	}
}

func TestStoringIsOffUntilItIsTurnedOn(t *testing.T) {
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
	for name, vars := range map[string]env{"no table": {"DATABASE_URL": "sqlite://:memory:", "PAYAMAK_STORE": "true"}, "no database": {"PAYAMAK_STORE": "true"}} {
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
		"smsir needs SMSIR_API_KEY":     {"PAYAMAK_FAILOVER": "smsir"},
		"failover can't use fake":       {"PAYAMAK_FAILOVER": "fake"},
		"PAYAMAK_TIMEOUT must be":       {"PAYAMAK_TIMEOUT": "0"},
		"SMSIR_LOW_CREDIT must be":      {"SMSIR_LOW_CREDIT": "-1"},
		"needs SMSIR_API_KEY":           {"SMSIR_LOW_CREDIT": "5"},
		"PAYAMAK_LOW_CREDIT_NUMBERS":    {"PAYAMAK_LOW_CREDIT_NUMBERS": "123"},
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
		"KAVENEGAR_API_KEY": "a", "SMSIR_API_KEY": "b", "MEDIANA_API_KEY": "c", "AMOOT_API_KEY": "d", "ASANAK_USERNAME": "g", "ASANAK_PASSWORD": "h",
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
	if _, err := payamak.Status(ctx, payamak.Receipt{Provider: payamak.Asanak, ID: "1"}); !errors.As(err, &invalid) || invalid.Reason != "this package can't ask asanak for delivery reports" {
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

func TestATextGoesToManyNumbers(t *testing.T) {
	client := boot(t, accounts(), laravel.Options{})
	ctx := client.Context()
	sms := payamaktest.New(t, client)

	results, err := payamak.To("۰۹۱۲۱۲۳۴۵۶۷", "0935 123 4567", "+989121234567").Via("kavenegar").SendEach(ctx, "سلام")
	if err != nil || len(results) != 2 || results[0].To != "09121234567" || results[1].To != "09351234567" {
		t.Fatalf("got %+v and %v", results, err)
	}
	sms.AssertSentCount(2)

	sms.Fail("kavenegar")
	results, err = payamak.To("09121234567", "09351234567").Via("kavenegar").Failover("smsir").SendEach(ctx, "سلام")
	if err != nil || results[0].Receipt.Provider != "smsir" || results[1].Err != nil {
		t.Errorf("got %+v and %v", results, err)
	}
	results, err = payamak.To("09121234567", "09351234567").Via("kavenegar").Failover().SendEach(ctx, "سلام")
	var failed *payamak.FailedError
	if err != nil || !errors.As(results[1].Err, &failed) {
		t.Errorf("got %+v and %v", results, err)
	}

	for want, pending := range map[string]*payamak.Pending{
		"number 2 of the list isn't an Iranian mobile number": payamak.To("09121234567", "123"),
		"the text has no numbers to go to":                    payamak.To(),
	} {
		if _, err := pending.SendEach(ctx, "سلام"); err == nil || err.Error() != "payamak: "+want {
			t.Errorf("got %v, not %q", err, want)
		}
	}
	var invalid *payamak.InvalidError
	if _, err := payamak.To("09121234567", "09351234567").Send(ctx, "سلام"); !errors.As(err, &invalid) {
		t.Errorf("got %v", err)
	}
	sms.AssertSentCount(4)

	canceled, cancel := context.WithCancel(ctx)
	cancel()
	results, err = payamak.To("09121234567").Via("smsir").SendEach(canceled, "سلام")
	if err != nil || !errors.Is(results[0].Err, context.Canceled) {
		t.Errorf("got %+v and %v", results, err)
	}
}

func TestManyNumbersAreStored(t *testing.T) {
	var sent []string
	client := boot(t, env{"PAYAMAK_STORE": "true"}, laravel.Options{Listeners: []laravel.Listener{
		laravel.Listen(func(_ context.Context, e payamak.MessageSent) error {
			sent = append(sent, e.To)
			return nil
		}),
	}})
	numbers := make([]string, 250)
	for i := range numbers {
		numbers[i] = fmt.Sprintf("0912%07d", i)
	}
	// A row that the database refuses doesn't lose the others, or the event.
	refused := numbers[120]
	if _, err := db.Unprepared(client.Context(), `create trigger refuse before insert on payamak_messages when new."to" = '`+refused+`' begin select raise(abort, 'no'); end`); err != nil {
		t.Fatal(err)
	}
	results, err := payamak.To(numbers...).SendEach(client.Context(), "سلام")
	if err != nil || len(results) != 250 || results[120].Err != nil {
		t.Fatalf("got %d results and %v", len(results), err)
	}
	if !slices.Equal(sent, numbers) {
		t.Errorf("%d events", len(sent))
	}
	var stored []string
	for _, row := range rows(t, client) {
		stored = append(stored, row.To)
	}
	if !slices.Equal(stored, slices.Delete(slices.Clone(numbers), 120, 121)) {
		t.Errorf("stored %d messages", len(stored))
	}
}

func TestALongListIsStoredWhileItGoesOut(t *testing.T) {
	var stored []int
	client := boot(t, env{"PAYAMAK_STORE": "true", "PAYAMAK_PROVIDER": "panel"}, laravel.Options{}, func(cfg *payamak.Config) {
		cfg.Providers = map[string]payamak.Provider{"panel": payamak.ProviderFunc(func(ctx context.Context, d payamak.Delivery) (string, error) {
			count, err := db.Table("payamak_messages").Count(ctx)
			if err != nil {
				t.Error(err)
			}
			stored = append(stored, count)

			return d.To, nil
		})}
	})
	numbers := make([]string, 250)
	for i := range numbers {
		numbers[i] = fmt.Sprintf("0912%07d", i)
	}
	if _, err := payamak.To(numbers...).SendEach(client.Context(), "سلام"); err != nil {
		t.Fatal(err)
	}
	if len(stored) != 250 || stored[99] != 0 || stored[100] != 100 || stored[249] != 200 || len(rows(t, client)) != 250 {
		t.Errorf("got %v", stored)
	}
}

func TestAMissingTableHasTwoReports(t *testing.T) {
	var reports []string
	client := boot(t, env{"PAYAMAK_STORE": "true"}, laravel.Options{Errors: web.Errors{
		Report: func(_ context.Context, err error) { reports = append(reports, err.Error()) },
	}})
	if _, err := db.Unprepared(client.Context(), "drop table payamak_messages"); err != nil {
		t.Fatal(err)
	}
	numbers := make([]string, 250)
	for i := range numbers {
		numbers[i] = fmt.Sprintf("0912%07d", i)
	}
	if results, err := payamak.To(numbers...).SendEach(client.Context(), "سلام"); err != nil || results[249].Err != nil {
		t.Fatalf("got %v", err)
	}
	if len(reports) != 2 || !strings.Contains(reports[0], "a message couldn't be stored") || !strings.Contains(reports[1], "249 more messages") {
		t.Errorf("got %d reports: %v", len(reports), reports)
	}
}

func TestALowCreditTextThatFailedIsTriedAgain(t *testing.T) {
	vars := accounts()
	vars["PAYAMAK_PROVIDER"], vars["PAYAMAK_FAILOVER"] = "smsir", ""
	vars["SMSIR_LOW_CREDIT"], vars["PAYAMAK_LOW_CREDIT_NUMBERS"] = "500", "09121234567"
	events := 0
	client := boot(t, vars, laravel.Options{Listeners: []laravel.Listener{
		laravel.Listen(func(context.Context, payamak.CreditLow) error {
			events++

			return nil
		}),
	}})
	var tries, works int
	service := laravel.ServicesOf[*payamak.Service](client.Context())
	service.FakeReads(lowCredit{})
	service.Fake(func(string, payamak.Message, payamak.Delivery) (string, error) {
		if tries++; tries < 3 {
			return "", payamak.Rejected("too many requests", payamak.FailureRateLimited)
		}
		works++

		return "1", nil
	})
	for range 5 {
		client.Command("payamak:credit --alert").AssertSuccessful()
	}
	if tries != 3 || works != 1 || events != 1 {
		t.Errorf("%d tries, %d texts, and %d events", tries, works, events)
	}
}

type lowCredit struct{ payamak.FakeReader }

func (lowCredit) Credit(string) (payamak.Balance, error) {
	return payamak.Balance{Amount: 100, Unit: "rial"}, nil
}

func TestLowCreditAlertsOnce(t *testing.T) {
	vars := accounts()
	vars["PAYAMAK_PROVIDER"], vars["PAYAMAK_FAILOVER"] = "smsir", "amoot"
	vars["AMOOT_API_KEY"], vars["AMOOT_SENDER"] = "key", "public"
	vars["SMSIR_LOW_CREDIT"], vars["PAYAMAK_LOW_CREDIT_NUMBERS"] = "500", "09121234567,09351234567"
	var low []payamak.CreditLow
	client := boot(t, vars, laravel.Options{Listeners: []laravel.Listener{
		laravel.Listen(func(_ context.Context, credit payamak.CreditLow) error {
			low = append(low, credit)

			return nil
		}),
	}})
	sms := payamaktest.New(t, client).Credit(payamak.Balance{Amount: 501, Unit: "rial"})

	credits, err := payamak.Credits(client.Context())
	if err != nil || len(credits) < 3 || credits[0].Provider != "smsir" || credits[0].Limit != 500 || credits[1].Provider != "amoot" || credits[0].Low() {
		t.Fatalf("got %+v and %v", credits, err)
	}

	check := func(credit int64, alerts int) {
		t.Helper()
		sms.Credit(payamak.Balance{Amount: credit, Unit: "rial"})
		client.Command("payamak:credit --alert").AssertSuccessful()
		if len(low) != alerts {
			t.Errorf("at %v there were %d alerts, not %d", credit, len(low), alerts)
		}
		sms.AssertSentCount(alerts * 2)
	}
	check(501, 0)
	check(500, 1)
	check(300, 1)
	check(900, 1)
	check(100, 2)
	sms.AssertSent(func(sent payamaktest.Sent) bool {
		return sent.To == "09351234567" && sent.Message.Text == "اعتبار پنل پیامک smsir کم شده است: 100 ریال"
	})
	client.Command("payamak:credit").AssertSuccessful().AssertOutputContains("Low")
	client.Command("schedule:list").AssertOutputContains("payamak:credit --alert")

	sms.Fail("smsir")
	client.Command("payamak:credit --alert").AssertSuccessful().AssertOutputContains("smsir")
	if len(low) != 2 {
		t.Errorf("a provider that doesn't answer isn't low")
	}
}

func TestFailuresHaveACode(t *testing.T) {
	var sent []payamak.MessageSent
	client := boot(t, env{}, laravel.Options{Listeners: []laravel.Listener{
		laravel.Listen(func(_ context.Context, e payamak.MessageSent) error {
			sent = append(sent, e)

			return nil
		}),
	}}, withFailover, func(cfg *payamak.Config) {
		text := func(id string, err error) payamak.Provider {
			return payamak.ProviderFunc(func(context.Context, payamak.Delivery) (string, error) { return id, err })
		}
		cfg.Providers = map[string]payamak.Provider{
			"empty": text("", payamak.Rejected("no money", payamak.FailureNoCredit)),
			"other": text("", payamak.Rejected("a wrong line")),
			"works": text("1", nil),
		}
	})
	ctx := client.Context()
	if _, err := payamak.To("09121234567").Via("empty").Failover("other", "works").Send(ctx, "سلام"); err != nil {
		t.Fatal(err)
	}
	want := []payamak.Attempt{
		{Provider: "empty", Reason: "no money", Failure: payamak.FailureNoCredit},
		{Provider: "other", Reason: "a wrong line", Failure: payamak.FailureRejected},
	}
	if len(sent) != 1 || !reflect.DeepEqual(sent[0].Attempts, want) {
		t.Errorf("sent %+v", sent)
	}

	sms := payamaktest.New(t, client).FailWith(payamak.FailureTemplateMissing, payamak.Kavenegar).Refuse(payamak.SMSIR)
	_, err := payamak.To("09121234567").Send(ctx, "سلام")
	var failed *payamak.FailedError
	if !errors.As(err, &failed) || failed.Attempts[0].Failure != payamak.FailureTemplateMissing || failed.Attempts[1].Failure != payamak.FailureRefused {
		t.Errorf("got %+v", err)
	}
	var asked *payamak.RequestError
	if _, err := payamak.Credit(ctx, payamak.Kavenegar); !errors.As(err, &asked) || asked.Failure != payamak.FailureTemplateMissing {
		t.Errorf("got %+v", err)
	}
	sms.AssertNothingSent()
}

func TestTheApplicationCanKeepTheAccounts(t *testing.T) {
	var found []payamak.Account
	var broken error
	asked := 0
	client := boot(t, env{"MEDIANA_API_KEY": "env", "PAYAMAK_PROVIDER": "mediana"}, laravel.Options{}, func(cfg *payamak.Config) {
		cfg.FindAccounts = func(context.Context) ([]payamak.Account, error) {
			asked++

			return found, broken
		}
	})
	ctx := client.Context()
	sms := payamaktest.New(t, client)
	expect := func(provider string, pending *payamak.Pending) {
		t.Helper()
		if receipt, err := pending.Send(ctx, "سلام"); err != nil || receipt.Provider != provider {
			t.Errorf("got %+v and %v, not %s", receipt, err, provider)
		}
	}
	fails := func(want string) {
		t.Helper()
		if _, err := payamak.To("09121234567").Send(ctx, "سلام"); err == nil || !strings.Contains(err.Error(), want) {
			t.Errorf("got %v, not %q", err, want)
		}
	}
	providersOf := func() string {
		t.Helper()
		credits, err := payamak.Credits(ctx)
		if err != nil {
			t.Fatal(err)
		}
		names := make([]string, len(credits))
		for i, credit := range credits {
			names[i] = credit.Provider
		}

		return strings.Join(names, " ")
	}
	to := payamak.To("09121234567")

	// Without any, the settings are used.
	expect("mediana", to)

	// Each change works in the next operation, in the same process.
	found = []payamak.Account{{Provider: "smsir", Key: "a"}, {Provider: "kavenegar", Key: "b", LowCredit: 500}}
	asked = 0
	expect("smsir", to)
	sms.Fail("smsir")
	expect("kavenegar", to)
	if names := providersOf(); names != "smsir kavenegar" || asked != 3 {
		t.Errorf("the credits are of %q, and the accounts were read %d times", names, asked)
	}
	sms.Work()

	found[0].Disabled = true
	expect("kavenegar", to)
	expect("kavenegar", to.Via("smsir"))
	if names := providersOf(); names != "kavenegar" {
		t.Errorf("the credits are of %q", names)
	}
	if status, err := payamak.Status(ctx, payamak.Receipt{Provider: "smsir", ID: "1"}); err != nil || status != payamak.DeliveryDelivered {
		t.Errorf("got %q and %v", status, err)
	}
	client.Command("schedule:list").AssertOutputContains("payamak:credit --alert")
	client.Command("payamak:credit --alert").AssertSuccessful().AssertOutputContains("kavenegar")

	found[1].Disabled = true
	fails("every account that could send this message is disabled")
	found = []payamak.Account{{Provider: "smsir"}}
	fails("the application's account for smsir needs a key")
	found = []payamak.Account{{Provider: "smsir", Key: "a"}, {Provider: "smsir", Key: "b"}}
	fails("more than one account for smsir")
	found = []payamak.Account{{Key: "a"}}
	fails("has no provider")
	broken = errors.New("the database is down")
	if _, err := to.Send(ctx, "سلام"); !errors.Is(err, broken) {
		t.Errorf("got %v", err)
	}
}
