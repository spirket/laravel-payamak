package payamak

import (
	"context"
	"errors"
	"flag"
	"fmt"
	"log/slog"
	"maps"
	"slices"
	"strconv"
	"strings"
	"time"

	"go.laravel.com"
	"go.laravel.com/cache"
	"go.laravel.com/console"
	"go.laravel.com/event"
)

// ProviderCredit is what is left in your account at one provider.
type ProviderCredit struct {
	// Provider is the provider's name.
	Provider string
	Balance  Balance
	// Limit is the account's [Account.LowCredit]. It is zero without one.
	Limit int
	// Err is an [*InvalidError] when this package can't ask the provider for its
	// credit, and a [*RequestError] when the provider didn't answer.
	Err error
}

// Low reports whether the credit has reached the limit.
func (c ProviderCredit) Low() bool {
	return c.Err == nil && c.Limit > 0 && c.Balance.Amount <= int64(c.Limit)
}

// CreditLow is the event of an account whose credit reached its limit. It comes
// once, and again only after the credit was above the limit in between. Listen to
// it to send a notification of your own.
type CreditLow struct {
	// Provider is the provider's name.
	Provider string
	Balance  Balance
	// Limit is the account's [Account.LowCredit].
	Limit int
}

// Credits asks every provider with an account for its credit: the default one,
// the failover providers, and then the others that have a key. A provider that
// can't be asked has an Err, and the others still have their credit.
func Credits(ctx context.Context) ([]ProviderCredit, error) {
	op, err := begin(ctx)
	if err != nil {
		return nil, err
	}

	return op.credits(ctx, false)
}

// credits asks the accounts for their credit, or only those that have a limit.
func (s operation) credits(ctx context.Context, onlyLimited bool) ([]ProviderCredit, error) {
	names := append([]string{s.cfg.Provider}, s.cfg.Failover...)
	for _, name := range slices.Sorted(maps.Keys(providers)) {
		if s.cfg.account(name).Key != "" {
			names = append(names, name)
		}
	}

	var credits []ProviderCredit
	for _, name := range names {
		account := s.cfg.account(name)
		if name == Fake || name == "" || account.Disabled || onlyLimited && account.LowCredit == 0 {
			continue
		}
		if slices.ContainsFunc(credits, func(c ProviderCredit) bool { return c.Provider == name }) {
			continue
		}
		balance, err := askIn(ctx, s, name, "credit", FakeReader.Credit, name, creditOf)
		if err := ctx.Err(); err != nil {
			return nil, err
		}
		credits = append(credits, ProviderCredit{Provider: name, Balance: balance, Limit: account.LowCredit, Err: err})
	}

	return credits, nil
}

// alertLasts is how long an account stays marked as low. The mark goes away
// earlier when the credit is above the limit again.
const alertLasts = 365 * 24 * time.Hour

// alert tells about the accounts that have become low since the last check.
func (s operation) alert(ctx context.Context, credits []ProviderCredit) error {
	for _, credit := range credits {
		if credit.Err != nil {
			args := []any{"provider", credit.Provider, "error", credit.Err}
			if failed, ok := errors.AsType[*RequestError](credit.Err); ok {
				args = append(args, "failure", failed.Failure)
			}
			slog.WarnContext(ctx, "A text message provider's credit couldn't be checked.", args...)
			continue
		}
		key := "payamak:low-credit:" + credit.Provider
		// unsent marks an alert whose text no number got yet, so the next check tries it
		// again.
		unsent := "payamak:low-credit-unsent:" + credit.Provider
		if !credit.Low() {
			if err := errors.Join(cache.Forget(ctx, key), cache.Forget(ctx, unsent)); err != nil {
				return err
			}
			continue
		}
		isNew, err := cache.Add(ctx, key, true, alertLasts)
		if err != nil {
			return err
		}
		if isNew {
			if err := cache.Put(ctx, unsent, true, alertLasts); err != nil {
				return err
			}
			if s.cfg.LowCreditLog {
				slog.WarnContext(ctx, "A text message provider's credit is low.",
					"provider", credit.Provider, "credit", credit.Balance.Amount, "unit", credit.Balance.Unit, "limit", credit.Limit)
			}
			if err := event.Dispatch(ctx, CreditLow{Provider: credit.Provider, Balance: credit.Balance, Limit: credit.Limit}); err != nil {
				laravel.Report(ctx, fmt.Errorf("payamak: a listener failed: %w", err))
			}
		}
		if waits, err := cache.Has(ctx, unsent); err != nil {
			return err
		} else if waits && (len(s.cfg.LowCreditNumbers) == 0 || s.textAlert(ctx, credit)) {
			if err := cache.Forget(ctx, unsent); err != nil {
				return err
			}
		}
	}

	return nil
}

// textAlert says whether a number got the text, or may have got it.
func (s operation) textAlert(ctx context.Context, credit ProviderCredit) bool {
	left := strings.TrimSpace(fmt.Sprint(credit.Balance.Amount, " ", persianUnits[credit.Balance.Unit]))
	results, err := To(s.cfg.LowCreditNumbers...).SendEach(ctx, "اعتبار پنل پیامک "+credit.Provider+" کم شده است: "+left)
	got := false
	for _, result := range results {
		_, isUnsure := errors.AsType[*UnconfirmedError](result.Err)
		got = got || result.Err == nil || isUnsure
		err = errors.Join(err, result.Err)
	}
	if err != nil {
		slog.WarnContext(ctx, "The text message about low credit wasn't sent to every number.", "provider", credit.Provider, "error", err)
	}

	return got
}

var persianUnits = map[string]string{"rial": "ریال", "messages": "پیامک"}

// creditCommand is payamak:credit. The schedule runs it with --alert.
type creditCommand struct{ alert bool }

func (*creditCommand) Name() string { return "payamak:credit" }

func (*creditCommand) Description() string {
	return "Show the credit of your text message providers"
}

func (c *creditCommand) Flags(flags *flag.FlagSet) {
	flags.BoolVar(&c.alert, "alert", false, "Check only the accounts with a LowCredit, and send the alerts")
}

func (c *creditCommand) Run(ctx context.Context, console *console.Console) error {
	op, err := begin(ctx)
	if err != nil {
		return err
	}
	credits, err := op.credits(ctx, c.alert)
	if err != nil {
		return err
	}
	if len(credits) == 0 {
		what := "an account"
		if c.alert {
			what = "a LowCredit"
		}
		console.Info("No text message provider has " + what + " in the settings.")

		return nil
	}

	rows := make([][]string, len(credits))
	for i, credit := range credits {
		row := []string{credit.Provider, strings.TrimSpace(fmt.Sprint(credit.Balance.Amount, " ", credit.Balance.Unit)), "", "OK"}
		if credit.Limit > 0 {
			row[2] = strconv.Itoa(credit.Limit)
		}
		switch {
		case credit.Err != nil:
			row[1], row[3] = "", strings.TrimPrefix(credit.Err.Error(), "payamak: ")
		case credit.Low():
			row[3] = "Low"
		}
		rows[i] = row
	}
	console.Table([]string{"Provider", "Credit", "Alert at", "Status"}, rows)
	if !c.alert {
		return nil
	}

	return op.alert(ctx, credits)
}
