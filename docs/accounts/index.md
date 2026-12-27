# Keep the SMS providers' accounts in your database

Read the providers and their keys from a table of your own, so that a change works at once.

With the accounts in a table, an admin can change the provider, a key, or the order of failover in a panel, without a new release. Give the package a function that reads them. It asks your function once for each message and each question, and it never keeps the answer. So a change works in the next message, also under Octane and in a queue worker that is already running. When your function finds nothing, the settings are used.

## Making the table

The package doesn't make this table, and how you store the accounts is up to you. For example, make a migration for a table with the name `sms_accounts`:

| Column | Type | Example |
| --- | --- | --- |
| `position` | Whole number | `1`. The first account that is on sends the messages, and the next ones are its failover, in order |
| `provider` | String, unique | `kavenegar`, a name from the [providers](../providers/index.md), or [your own](../custom/index.md) |
| `username` | String, empty by default | For the providers that need one |
| `key` | Text | The API key or the password, encrypted |
| `sender` | String, empty by default | `2000500666` |
| `low_credit` | Whole number, 0 by default | `500000`, for an [alert](../reports/#alert). 0 means no alert |
| `disabled` | Boolean, false by default | Turns the account off |

Keep the keys encrypted, as below, so that a copy of the database can't send messages from your account.

## Reading the accounts

```go
// models/sms_account.go
type SMSAccount struct {
	Provider  string
	Username  string
	Key       crypt.Encrypted[string]
	Sender    string
	LowCredit int
	Disabled  bool
}

func FindSMSAccounts(ctx context.Context) ([]payamak.Account, error) {
	rows, err := db.Table("sms_accounts").OrderBy("position").Get[SMSAccount](ctx)
	accounts := make([]payamak.Account, len(rows))
	for i, row := range rows {
		accounts[i] = payamak.Account{
			Provider:  row.Provider,
			Username:  row.Username,
			Key:       row.Key.Value,
			Sender:    row.Sender,
			LowCredit: row.LowCredit,
			Disabled:  row.Disabled,
		}
	}

	return accounts, err
}
```

```go
// bootstrap/app.go
// In Options:
Packages: []laravel.Package{
	payamak.New(func(cfg *payamak.Config) {
		cfg.FindAccounts = models.FindSMSAccounts
	}),
},
```

```rust
// src/models/sms_account.rs
use laravel::crypt::Encrypted;
use laravel::db;
use laravel_payamak::{Account, FindAccounts};

#[derive(db::FromRow)]
struct SmsAccount {
    provider: String,
    username: String,
    key: Encrypted<String>,
    sender: String,
    low_credit: i64,
    disabled: bool,
}

pub struct SmsAccounts;

impl FindAccounts for SmsAccounts {
    async fn find(&self) -> laravel::Result<Vec<Account>> {
        let rows: Vec<SmsAccount> = db::table("sms_accounts").order_by("position").get().await?;

        Ok(rows
            .into_iter()
            .map(|row| Account {
                provider: row.provider,
                username: row.username,
                key: row.key.into_inner(),
                sender: row.sender,
                low_credit: row.low_credit.try_into().ok(),
                disabled: row.disabled,
                ..Account::default()
            })
            .collect())
    }
}
```

```rust
// src/app.rs
// In with_providers:
providers.add(PayamakServiceProvider::new().with_accounts(SmsAccounts));
```

```php
// app/Models/SmsAccount.php
class SmsAccount extends Model
{
    protected $casts = ['key' => 'encrypted', 'disabled' => 'boolean'];
}
```

```php
// app/Providers/AppServiceProvider.php
use App\Models\SmsAccount;
use Negahi\Payamak\Facades\Payamak;

public function boot(): void
{
    Payamak::accountsUsing(fn () => SmsAccount::orderBy('position')->get()->map->only([
        'provider', 'username', 'key', 'sender', 'low_credit', 'disabled',
    ]));
}
```

## What the accounts change

- They take the place of `PAYAMAK_PROVIDER`, `PAYAMAK_FAILOVER`, and the variables of each provider. The other settings, such as the timeout, stay where they are.
- **An account that is off** is skipped, also when your code names it with `via`. The first account that is on then takes its place. You can still ask what became of the messages that it sent.
- **A mistake**, such as an account without a key, is an error when you send, not when the application starts. So let the admin send a test message after a change.
- **When the database is down**, you get its error, and nothing is sent. The package doesn't use the settings in secret.
- The function runs for every message. If you cache its answer, remove the key when an admin saves an account, and use a cache that every process shares.
- The hourly check of the credit is always in the schedule, and it asks only the accounts that have a `low_credit`.
- `url` is there too, for a [sandbox](../providers/#sandbox).

