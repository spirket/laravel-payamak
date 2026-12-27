# Keep the SMS providers' accounts in your database

Read the providers and their keys from a table of your own, so that a change applies to the next message.

You may keep the providers' accounts in a table of your own, so that an admin can change the provider, a key, or the order of failover in a panel. The package calls your function once for each message or question and never keeps the result. A change applies to the next message, even under Octane or in a queue worker that is already running. If the function returns nothing, the package uses the settings.

## Creating the table

The package doesn't create this table. For example, you may create a migration for a table named `sms_accounts`:

| Column | Type | Example |
| --- | --- | --- |
| `position` | Whole number | `1`. The first account that is on sends the messages, and the next ones are its failover, in order |
| `provider` | String, unique | `kavenegar`, a name from the [providers](../providers/index.md), or [your own](../custom/index.md) |
| `username` | String, empty by default | For the providers that need one |
| `key` | Text | The API key or the password, encrypted |
| `sender` | String, empty by default | `2000500666` |
| `low_credit` | Whole number, 0 by default | `500000`, for an [alert](../reports/#alert). 0 means no alert |
| `disabled` | Boolean, false by default | Turns the account off |

> [!WARNING]
> Encrypt the keys, as in the example below. Otherwise, anyone with a copy of your database can send messages from your account.

## Reading the accounts

Give the package a function that returns the accounts in order:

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

## How stored accounts work

- They replace `PAYAMAK_PROVIDER`, `PAYAMAK_FAILOVER`, and the variables of each provider. The other settings, such as the timeout, still apply.
- A disabled account is skipped, even when your code names it with `via`. The first enabled account takes its place. You can still ask for the status of the messages that it sent.
- A mistake, such as an account without a key, gives an error when you send and not when the application starts. Let the admin send a test message after each change.
- If the database is down, you get its error and nothing is sent. The package doesn't fall back to the settings.
- If you cache the result, remove the key when an admin saves an account, and use a cache that all processes share.
- The hourly credit check is always in the schedule, and it asks only the accounts that have a `low_credit`.
- To use a [sandbox](../providers/#sandbox), return a `url` too.

