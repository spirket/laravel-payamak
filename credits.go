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
	return c.Err == nil && c.Limit > 0 && c.Balance.Amount <= float64(c.Limit)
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
	cfg := laravel.ServicesOf[*Service](ctx).cfg
	names := append([]string{cfg.Provider}, cfg.Failover...)
	for _, name := range slices.Sorted(maps.Keys(providers)) {
		if cfg.account(name).Key != "" {
			names = append(names, name)
		}
	}

	var credits []ProviderCredit
	for _, name := range names {
		if name == Fake || slices.ContainsFunc(credits, func(c ProviderCredit) bool { return c.Provider == name }) {
			continue
		}
		balance, err := Credit(ctx, name)
		if err := ctx.Err(); err != nil {
			return nil, err
		}
		credits = append(credits, ProviderCredit{Provider: name, Balance: balance, Limit: cfg.account(name).LowCredit, Err: err})
	}

	return credits, nil
}

// alertLasts is how long an account stays marked as low. The mark goes away
// earlier when the credit is above the limit again.
const alertLasts = 365 * 24 * time.Hour

// alert tells about the accounts that have become low since the last check.
func (s *Service) alert(ctx context.Context, credits []ProviderCredit) error {
	for _, credit := range credits {
		if credit.Limit == 0 {
			continue
		}
		if credit.Err != nil {
			slog.WarnContext(ctx, "A text message provider's credit couldn't be checked.", "provider", credit.Provider, "error", credit.Err)
			continue
		}
		key := "payamak:low-credit:" + credit.Provider
		if !credit.Low() {
			if err := cache.Forget(ctx, key); err != nil {
				return err
			}
			continue
		}
		if isNew, err := cache.Add(ctx, key, true, alertLasts); err != nil || !isNew {
			if err != nil {
				return err
			}
			continue
		}

		if s.cfg.LowCreditLog {
			slog.WarnContext(ctx, "A text message provider's credit is low.",
				"provider", credit.Provider, "credit", credit.Balance.Amount, "unit", credit.Balance.Unit, "limit", credit.Limit)
		}
		if err := event.Dispatch(ctx, CreditLow{Provider: credit.Provider, Balance: credit.Balance, Limit: credit.Limit}); err != nil {
			laravel.Report(ctx, fmt.Errorf("payamak: a listener failed: %w", err))
		}
		if len(s.cfg.LowCreditNumbers) > 0 {
			s.textAlert(ctx, credit)
		}
	}

	return nil
}

func (s *Service) textAlert(ctx context.Context, credit ProviderCredit) {
	left := strings.TrimSpace(amount(credit.Balance.Amount) + " " + persianUnits[credit.Balance.Unit])
	results, err := To(s.cfg.LowCreditNumbers...).SendEach(ctx, "اعتبار پنل پیامک "+credit.Provider+" کم شده است: "+left)
	for _, result := range results {
		err = errors.Join(err, result.Err)
	}
	if err != nil {
		slog.WarnContext(ctx, "The text message about low credit wasn't sent to every number.", "provider", credit.Provider, "error", err)
	}
}

var persianUnits = map[string]string{"rial": "ریال", "toman": "تومان", "messages": "پیامک"}

func amount(n float64) string { return strconv.FormatFloat(n, 'f', -1, 64) }

// creditCommand is payamak:credit. The schedule runs it with --alert.
type creditCommand struct{ alert bool }

func (*creditCommand) Name() string { return "payamak:credit" }

func (*creditCommand) Description() string {
	return "Show the credit of your text message providers"
}

func (c *creditCommand) Flags(flags *flag.FlagSet) {
	flags.BoolVar(&c.alert, "alert", false, "Send the alerts for the accounts whose credit is low")
}

func (c *creditCommand) Run(ctx context.Context, console *console.Console) error {
	credits, err := Credits(ctx)
	if err != nil {
		return err
	}
	if len(credits) == 0 {
		console.Info("No text message provider has an account in the settings.")

		return nil
	}

	rows := make([][]string, len(credits))
	for i, credit := range credits {
		row := []string{credit.Provider, strings.TrimSpace(amount(credit.Balance.Amount) + " " + credit.Balance.Unit), "", "OK"}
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

	return laravel.ServicesOf[*Service](ctx).alert(ctx, credits)
}
