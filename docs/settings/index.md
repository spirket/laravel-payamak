# Settings of Laravel Payamak

Every variable of the package and what it is unless you set it.

| Variable | Unless set | |
| --- | --- | --- |
| `PAYAMAK_PROVIDER` | `fake` | The first provider |
| `PAYAMAK_FAILOVER` | Empty | The next providers, with commas. Failover is off when it is empty |
| `PAYAMAK_ALLOW_DUPLICATES` | `false` | Go on after a lost answer, even if the message can arrive twice |
| `PAYAMAK_TIMEOUT` | `10` | The most seconds for one request |
| `PAYAMAK_FAKE_RESULT` | `sent` | What the fake provider answers: `sent`, `failed`, or `unconfirmed` |
| `PAYAMAK_LOW_CREDIT_LOG` | `true` | Write a warning to the log when the [credit is low](../reports/#alert) |
| `PAYAMAK_LOW_CREDIT_NUMBERS` | Empty | The numbers that get a text message about it, with commas |
| `PAYAMAK_STORE` | `false` | Keep the messages in [the table that you published](../stored/index.md) |

Each provider's variables are in [Providers](../providers/index.md), and each can also have `<PROVIDER>_LOW_CREDIT`, such as `KAVENEGAR_LOW_CREDIT`. In code, the settings are in `payamak.New(func(cfg *payamak.Config) { ... })` in Go, the `PayamakConfig` section in Rust, and `config/payamak.php` in PHP.

The package reads the settings again for each message, and [accounts from your database](../accounts/index.md) come before the ones here.

