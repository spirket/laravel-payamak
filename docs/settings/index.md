# Settings of Laravel Payamak

Every variable of the package and what it is unless you set it.

| Variable | Unless set | |
| --- | --- | --- |
| `PAYAMAK_PROVIDER` | `fake` | The first provider |
| `PAYAMAK_FAILOVER` | Empty | The next providers, with commas. Failover is off when it is empty |
| `PAYAMAK_ALLOW_DUPLICATES` | `false` | Go on after a lost answer, even if the message can arrive twice |
| `PAYAMAK_TIMEOUT` | `10` | The most seconds for one request |
| `PAYAMAK_FAKE_RESULT` | `sent` | What the fake provider answers: `sent`, `failed`, or `unconfirmed` |
| `PAYAMAK_STORE` | On for `fake` only | Keep the messages in the database |
| `PAYAMAK_INBOX` | On for `APP_ENV=local` only | Show the stored messages at `/payamak` |

Each provider's variables are in [Providers](../providers/index.md). In code, the settings are in `payamak.New(func(cfg *payamak.Config) { ... })` in Go, the `PayamakConfig` section in Rust, and `config/payamak.php` in PHP.

