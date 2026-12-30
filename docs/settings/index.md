# Configure Laravel Payamak

Find Laravel Payamak environment variables and defaults for SMS providers, templates and delivery settings.

Set these variables in `.env`:

| Variable | Default | What it does |
| --- | --- | --- |
| `PAYAMAK_PROVIDER` | `fake` | The first provider |
| `PAYAMAK_FAILOVER` | Empty | The next providers, separated by commas. Failover is off when this is empty |
| `PAYAMAK_ALLOW_DUPLICATES` | `false` | Continue after a lost answer, even if the message may arrive twice |
| `PAYAMAK_TIMEOUT` | `10` | The longest time for one request, in seconds |
| `PAYAMAK_FAKE_RESULT` | `sent` | What the fake provider answers: `sent`, `failed`, or `unconfirmed` |
| `PAYAMAK_LOW_CREDIT_LOG` | `true` | Write a warning to the log when the [credit is low](../reports/#alert) |
| `PAYAMAK_LOW_CREDIT_NUMBERS` | Empty | The numbers that get a text message about it, separated by commas |
| `PAYAMAK_STORE` | `false` | Keep the messages in [the table that you published](../stored/index.md) |

The variables of each provider are in [Providers](../providers/#variables). Each provider may also have `<PROVIDER>_LOW_CREDIT`, such as `KAVENEGAR_LOW_CREDIT`.

You may also change the settings in code: in `payamak.New(func(cfg *payamak.Config) { ... })` in Go, in the `PayamakConfig` section in Rust, and in `config/payamak.php` in PHP.

The package reads the settings again for each message. [Accounts from your database](../accounts/index.md) take priority over the variables.

