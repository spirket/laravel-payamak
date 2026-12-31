# Laravel Payamak — Iranian SMS providers and failover

[Packagist](https://packagist.org/packages/spirket/laravel-payamak) · [Documentation](https://spirket.github.io/laravel-payamak/) · [Releases](https://github.com/spirket/laravel-payamak/releases)

![laravel-payamak example](docs/images/overview.png)

Laravel Payamak connects Laravel to 16 Iranian SMS providers through one API. Send verification codes, configure a fallback provider and check delivery reports. You choose the provider in `.env`, and your code stays the same when you change it. The package works with [Laravel for PHP](https://github.com/laravel/framework) 10 to 13, [Laravel Go](https://github.com/laravel/go-framework), and [Laravel Rust](https://github.com/laravel/rust-framework). [راهنمای فارسی](README.fa.md)

The providers are Kavenegar, sms.ir, Melipayamak, Farapayamak, FarazSMS, Payam Resan, NikSMS, Ghasedak, Magfa, IPPanel, Asanak, Amoot, MsgWay, Najva, Mediana, and Raygan SMS. You may also [add your own](#custom-providers).

- **Failover:** when a provider refuses a message or is down, the next one sends it. A message that may already have been sent is not sent again.
- **Templates:** one name of your own for a template at every provider, from the settings or from your database.
- **Voice calls:** nine providers can read a login code to the person who answers.
- **Reports and credit:** delivery reports, account credit, low-credit alerts, received messages, and scheduled messages, where the provider documents them.
- **Bulk messages:** one text to many numbers, with a separate result for each number.
- **Error codes:** every failure has a code, such as `no_credit`, for your own messages and alerts.
- **Accounts from your database:** an admin can change a provider or a key without a new release.
- **Laravel integration:** notifications, queues, and events, a `fake` provider for development, and a fake for tests.

The package adds no table, route, or page to your application. You publish the parts that you want.

## Contents

[Installation](#installation) · [Sending messages](#sending-messages) · [Providers](#providers) · [Provider features](#provider-features) · [Templates and login codes](#templates-and-login-codes) · [Templates in your database](#templates-in-your-database) · [Accounts in your database](#accounts-in-your-database) · [Voice calls](#voice-calls) · [Reports, credit, and scheduling](#reports-credit-and-scheduling) · [Failover](#failover) · [Error handling](#error-handling) · [Notifications and queues](#notifications-and-queues) · [The fake provider](#the-fake-provider) · [Testing](#testing) · [Custom providers](#custom-providers) · [Events](#events) · [Stored messages](#stored-messages) · [Configuration](#configuration) · [Going to production](#going-to-production) · [Migrating from kavenegar/laravel](#migrating-from-kavenegarlaravel) · [Upgrading](#upgrading) · [Security notes](#security-notes)

## Installation

Install the package in your application:

```sh go
go get github.com/spirket/laravel-payamak
```

```sh rust
cargo add laravel-payamak
```

```sh php
composer require spirket/laravel-payamak
```

In PHP, Laravel discovers the service provider, so no other step is needed. In Go and Rust, register the package in your application:

```go
// bootstrap/app.go
import (
	"github.com/spirket/laravel-payamak"
	"go.laravel.com"
)

func Options() laravel.Options {
	return laravel.Options{
		// Keep what is here already, and add the package:
		Packages: []laravel.Package{
			payamak.New(),
		},
	}
}
```

```rust
// src/app.rs
use laravel::Application;
use laravel::foundation::ApplicationBuilder;
use laravel_payamak::PayamakServiceProvider;

pub fn configure() -> ApplicationBuilder {
    // Keep what is here already, and add the package:
    Application::configure().with_providers(|providers| {
        providers.add(PayamakServiceProvider::new());
    })
}
```

Until you configure a provider, the package uses the `fake` provider, which sends nothing. To send real messages, set a provider and its key in `.env`:

```ini
# .env
PAYAMAK_PROVIDER=kavenegar
KAVENEGAR_API_KEY=your-key
KAVENEGAR_SENDER=2000500666
```

You may also [keep the accounts in your database](#accounts-in-your-database), so that an admin can change them in a panel.

> [!NOTE]
> The package doesn't change your database and adds no routes. To keep a history of messages, or to read them in a page during development, [publish the migrations and the page](#stored-messages).

## Sending messages

To send a text message, pass the number to `To` and the text to `Send`. The receipt tells you which provider accepted the message, and the ID that the provider gave it:

```go
import payamak "github.com/spirket/laravel-payamak"

receipt, err := payamak.To("09121234567").Send(r, "سفارش شما ارسال شد.")
if err != nil {
	return web.Fail(err)
}
// receipt.Provider is "kavenegar", and receipt.ID is its number for the message.
```

```rust
let receipt = laravel_payamak::to("09121234567").send("سفارش شما ارسال شد.").await?;
// receipt.provider is "kavenegar", and receipt.id is its number for the message.
```

```php
use Negahi\Payamak\Facades\Payamak;

$receipt = Payamak::to('09121234567')->send('سفارش شما ارسال شد.');
// $receipt->provider is "kavenegar", and $receipt->id is its number for the message.
```

You may write the number in any common form: `09121234567`, `+98 912 123 4567`, `00989121234567`, or `۰۹۱۲۱۲۳۴۵۶۷`. Only Iranian mobile numbers are accepted.

If the message can't be sent, you get an error that says why, and whether it is safe to try again. See [Error handling](#error-handling).

### One text to many numbers

To send the same text to several numbers, use `SendEach`. Each number has its own result, so one failure doesn't hide the others:

```go
results, err := payamak.To("09121234567", "09351234567").SendEach(ctx, "فردا تعطیل هستیم.")
if err != nil {
	return err // Nothing was sent, such as when one of the numbers is wrong.
}
for _, sent := range results {
	if sent.Err != nil {
		slog.ErrorContext(ctx, "A text wasn't sent.", "error", sent.Err)
	}
	// Otherwise sent.Receipt is the receipt of sent.To.
}
```

```rust
let results = laravel_payamak::to_many(["09121234567", "09351234567"])
    .send_each("فردا تعطیل هستیم.")
    .await?; // With an error here, nothing was sent, such as when one of the numbers is wrong.
for sent in &results {
    if let Err(error) = &sent.result {
        println!("a text wasn't sent: {error}");
    }
    // Otherwise sent.result has the receipt of sent.to.
}
```

```php
// With an exception here, nothing was sent, such as when one of the numbers is wrong.
$results = Payamak::to('09121234567', '09351234567')->sendEach('فردا تعطیل هستیم.');
foreach ($results as $sent) {
    if ($sent->error !== null) {
        report($sent->error);
    }
    // Otherwise $sent->receipt is the receipt of $sent->to.
}
```

Each number also has its own row in the [stored messages](#stored-messages) and its own [event](#events). A number that appears twice gets the text once.

Seven providers accept many numbers in one request, up to 200 at a time. For the others, the package makes one request for each number. The [table of features](#reports-credit-and-more) shows the limit of each provider. With [failover](#failover) on, the next provider gets only the numbers that weren't sent.

If the provider fails for one number, the others still get the text. The package stops asking the provider when the provider itself has the problem:

- after one answer that says that the account has no credit or that the key is wrong
- after 3 requests in a row that didn't connect or got no clear answer
- after 5 requests in a row that got the answer "too many requests"
- after 20 requests in a row that were rejected for another reason

The numbers that are left go to the next provider. Without one they fail, and it is safe to send to them again.

This method sends text only. To send a template to many people, queue a [notification](#notifications-and-queues) for each of them.

> [!WARNING]
> For thousands of numbers, call this method in a queued job, and turn off retries for that job. A job that runs again sends the text to every number again.

A provider that gets one number at a time can need minutes for a long list, and a job has a time limit. Split the list into jobs of about 1,000 numbers, and give them enough time. With [stored messages](#storing-messages) on, the rows are written during the sending. If a worker stops in the middle, the table shows who has the text, except for about the last second.

## Providers

### Provider variables

Set `PAYAMAK_PROVIDER` to a name from this table, and set the variables of that provider in `.env`:

| Name | Variables | Templates |
| --- | --- | --- |
| `kavenegar` | `KAVENEGAR_API_KEY`, `KAVENEGAR_SENDER` (optional) | By name, up to five values |
| `smsir` | `SMSIR_API_KEY`, `SMSIR_SENDER` | By number |
| `melipayamak` | `MELIPAYAMAK_USERNAME`, `MELIPAYAMAK_API_KEY`, `MELIPAYAMAK_SENDER` | By number (`bodyId`) |
| `farapayamak` | `FARAPAYAMAK_USERNAME`, `FARAPAYAMAK_API_KEY`, `FARAPAYAMAK_SENDER` | By number (`bodyId`) |
| `farazsms` | `FARAZSMS_API_KEY`, `FARAZSMS_SENDER` | By code |
| `payamresan` | `PAYAMRESAN_API_KEY`, `PAYAMRESAN_SENDER` | By key |
| `niksms` | `NIKSMS_USERNAME`, `NIKSMS_PASSWORD`, `NIKSMS_SENDER` | None. Use a [text](#templates-and-login-codes) |
| `ghasedak` | `GHASEDAK_API_KEY`, `GHASEDAK_SENDER` (optional) | By name |
| `magfa` | `MAGFA_USERNAME` (`username/domain`), `MAGFA_PASSWORD`, `MAGFA_SENDER` | None. Use a [text](#templates-and-login-codes) |
| `ippanel` | `IPPANEL_API_KEY`, `IPPANEL_SENDER` (such as `+983000505`) | By code |
| `asanak` | `ASANAK_USERNAME`, `ASANAK_PASSWORD`, `ASANAK_SENDER` | By number |
| `amoot` | `AMOOT_API_KEY`, `AMOOT_SENDER` (`public` for the shared line) | By number |
| `msgway` | `MSGWAY_API_KEY` | By number. It sends only templates, and no text |
| `najva` | `NAJVA_API_KEY`, `NAJVA_SENDER` (optional for text) | By name, up to five values |
| `mediana` | `MEDIANA_API_KEY`, `MEDIANA_SENDER` (optional) | By code |
| `raygansms` | `RAYGANSMS_USERNAME`, `RAYGANSMS_PASSWORD`, `RAYGANSMS_SENDER` | None. Use a [text](#templates-and-login-codes) |
| `fake` | None | Any |

If the chosen provider has no key, the application doesn't start in Go and Rust. In PHP, you get an error when you send.

### The sender line

The sender is the number of your line. You don't need one if your application sends only templates, except at FarazSMS, IPPanel, and Najva. Najva also requires you to register your server's IP address in its panel.

### Using a sandbox

Some providers have a sandbox at another address. To use it, change the URL of that account:

```go
// bootstrap/app.go
// In Options:
Packages: []laravel.Package{
	payamak.New(func(cfg *payamak.Config) {
		cfg.Accounts[payamak.PayamResan].URL = "https://www.payam-resan.com/uapi/v4/sandbox"
	}),
},
```

```rust
// src/app.rs
use laravel_payamak::{PayamakConfig, PayamakServiceProvider};

Application::configure()
    .with_providers(|providers| {
        providers.add(PayamakServiceProvider::new());
    })
    .with_config(|config, _env| {
        let accounts = &mut config.section_mut::<PayamakConfig>().accounts;
        accounts.entry("payamresan".to_owned()).or_default().url = "https://www.payam-resan.com/uapi/v4/sandbox".to_owned();
    })
```

```php
// config/payamak.php
'accounts' => [
    'payamresan' => [
        // Keep the other lines.
        'url' => 'https://www.payam-resan.com/uapi/v4/sandbox',
    ],
],
```

## Provider features

### Supported by the package

This table shows what you can do with each provider through the package. ✓ means that the package supports it, and — means that it doesn't.

| Provider | Text | Templates | Spaces in a template's value | Voice call | Finds a message after a lost answer |
| --- | --- | --- | --- | --- | --- |
| `kavenegar` | ✓ | ✓ | `token10`, `token20` | ✓ Any text, and templates | ✓ |
| `smsir` | ✓ | ✓ | ✓ | — | — |
| `melipayamak` | ✓ | ✓ | ✓ | ✓ Any text | — |
| `farapayamak` | ✓ | ✓ | ✓ | — | — |
| `farazsms` | ✓ | ✓ | ✓ | ✓ Only a code | ✓ |
| `payamresan` | ✓ | ✓ | ✓ | ✓ Only a code | ✓ |
| `niksms` | ✓ | — | — | — | — |
| `ghasedak` | ✓ | ✓ | ✓ | ✓ Any text, and templates | ✓ |
| `magfa` | ✓ | — | — | — | ✓ |
| `ippanel` | ✓ | ✓ | ✓ | ✓ Only a code | — |
| `asanak` | ✓ | ✓ | ✓ | ✓ Only a code | — |
| `amoot` | ✓ | ✓ | ✓ | — | — |
| `msgway` | — | ✓ | ✓ | ✓ Only templates | — |
| `najva` | ✓ | ✓ | `token10`, `token20` | — | — |
| `mediana` | ✓ | ✓ | ✓ | ✓ Only a code | — |
| `raygansms` | ✓ | — | — | — | — |

### Reading the table

- **Spaces in a template's value:** ✓ means that the provider's documentation has no rule against spaces. The other limits are in [Limits of template values](#limits-of-template-values).
- **Finds a message after a lost answer:** when the provider's answer never arrives, the package can find out whether the message was sent. At Kavenegar this works for text and not for templates.

### Reports, credit, and more

These features are explained in [Reports, credit, and scheduling](#reports-credit-and-scheduling) and in [One text to many numbers](#one-text-to-many-numbers).

| Provider | Delivery report | Credit | Received messages | Send later | Many at once |
| --- | --- | --- | --- | --- | --- |
| `kavenegar` | ✓ | ✓ In rials | ✓ | ✓ | ✓ Up to 200 |
| `smsir` | ✓ | ✓ | ✓ | ✓ From one hour on | ✓ Up to 100 |
| `melipayamak` | ✓ | ✓ In messages | — | — | — |
| `farapayamak` | ✓ | ✓ In messages | — | — | — |
| `farazsms` | ✓ | ✓ In rials | ✓ | — | — |
| `payamresan` | ✓ | ✓ In rials | ✓ | ✓ | ✓ Up to 99 |
| `niksms` | ✓ | ✓ In rials | — | — | — |
| `ghasedak` | ✓ | ✓ In rials | ✓ | ✓ | — |
| `magfa` | ✓ | ✓ | ✓ | — | ✓ Up to 100 |
| `ippanel` | ✓ | ✓ | ✓ | ✓ | — |
| `asanak` | — | ✓ In rials | — | — | ✓ Up to 100 |
| `amoot` | ✓ | ✓ In rials | ✓ | — | ✓ Up to 100 |
| `msgway` | ✓ | ✓ | — | — | — |
| `najva` | ✓ | ✓ | ✓ | ✓ | ✓ Up to 100 |
| `mediana` | ✓ | ✓ | ✓ | — | — |
| `raygansms` | ✓ | ✓ | — | ✓ | — |

- **Delivery reports and received messages:** the package can't read an answer that the provider doesn't document. This is the case for delivery reports at Asanak, and for received messages at Melipayamak, Farapayamak, NikSMS, and Raygan SMS.
- **NikSMS and Amoot** document only a part of their answers. The rest comes from public code that uses them. NikSMS reports that a message was sent, but never that the phone received it.
- **Send later:** FarazSMS, Asanak, Amoot, and Mediana don't document the format or the time zone of the time, so the package doesn't schedule messages with them.
- **Many at once:** ✓ means that the numbers go in one request. With —, the package makes a request for each number, so [sending to many numbers](#one-text-to-many-numbers) still works. Some of these providers accept several numbers, but give one ID for all of them, and a delivery report needs an ID for each number. MsgWay sends no text.

### Outside the package

For these features, use the provider's panel or its own API:

| Provider | What the package doesn't do |
| --- | --- |
| `melipayamak` | Received messages, sending later, calls from an audio file |
| `farapayamak` | Received messages, sending later |
| `farazsms` | Sending later, calls from an audio file |
| `niksms` | Received messages, sending later |
| `asanak` | Delivery reports, received messages, sending later, calls from an audio file |
| `amoot` | Sending later |
| `msgway` | Messengers |
| `najva` | Messengers, email, push |
| `mediana` | Sending later, messengers, email |
| `raygansms` | Received messages, templates, with an access code |

This information comes from the documentation of each provider in December 2026.

## Templates and login codes

A template (<span dir="rtl">پترن</span>) is a text that the provider approves in advance. The provider sends it from its own line, so it arrives faster than normal text, and it reaches numbers that have blocked advertising. Use templates for login codes and order updates.

### Defining templates

Create the template in the provider's panel. Then give it a name of your own in the settings, with the provider's ID for it:

```go
// bootstrap/app.go
// In Options:
Packages: []laravel.Package{
	payamak.New(func(cfg *payamak.Config) {
		cfg.Templates = map[string]map[string]payamak.Template{
			"login": {
				payamak.Kavenegar:   {ID: "login-code"},
				payamak.SMSIR:       {ID: "123456", Params: []string{"CODE=code"}},
				payamak.Melipayamak: {ID: "4455"},
				payamak.NikSMS:      {Text: "کد ورود شما: {code}"},
			},
			"order": {
				payamak.Kavenegar:   {ID: "order-sent", Params: []string{"token=number", "token10=name"}},
				payamak.Melipayamak: {ID: "7788", Params: []string{"name", "number"}},
			},
		}
	}),
},
```

```rust
// src/app.rs
use laravel_payamak::{PayamakConfig, PayamakServiceProvider, Template};

Application::configure()
    .with_providers(|providers| {
        providers.add(PayamakServiceProvider::new());
    })
    .with_config(|config, _env| {
        config.section_mut::<PayamakConfig>().templates = [
            (
                "login".to_owned(),
                [
                    ("kavenegar".to_owned(), Template::id("login-code")),
                    ("smsir".to_owned(), Template::id("123456").params(["CODE=code"])),
                    ("melipayamak".to_owned(), Template::id("4455")),
                    ("niksms".to_owned(), Template::text("کد ورود شما: {code}")),
                ]
                .into(),
            ),
            (
                "order".to_owned(),
                [
                    ("kavenegar".to_owned(), Template::id("order-sent").params(["token=number", "token10=name"])),
                    ("melipayamak".to_owned(), Template::id("7788").params(["name", "number"])),
                ]
                .into(),
            ),
        ]
        .into();
    })
```

```php
// config/payamak.php
'templates' => [
    'login' => [
        'kavenegar' => ['id' => 'login-code'],
        'smsir' => ['id' => '123456', 'params' => ['CODE=code']],
        'melipayamak' => ['id' => '4455'],
        'niksms' => ['text' => 'کد ورود شما: {code}'],
    ],
    'order' => [
        'kavenegar' => ['id' => 'order-sent', 'params' => ['token=number', 'token10=name']],
        'melipayamak' => ['id' => '7788', 'params' => ['name', 'number']],
    ],
],
```

In PHP, publish the configuration file first:

```sh
php artisan vendor:publish --tag=payamak-config
```

### Sending a template

Send the template by the name that you gave it, with the value of each variable:

```go
_, err := payamak.To(mobile).Template(ctx, "login", payamak.Vars{"code": "4821"})
_, err = payamak.To(mobile).Template(ctx, "order", payamak.Vars{"name": "علی", "number": "1405"})
```

```rust
laravel_payamak::to(mobile).template("login", [("code", 4821)]).await?;
laravel_payamak::to(mobile).template("order", [("name", "علی"), ("number", "1405")]).await?;
```

```php
Payamak::to($mobile)->template('login', ['code' => 4821]);
Payamak::to($mobile)->template('order', ['name' => 'علی', 'number' => '1405']);
```

If you use one provider without failover, you may skip the settings and send the provider's own name for the template, such as `template('login-code', ...)` at Kavenegar.

### Template options

- **`id`** is the template's name, number, or code at the provider.
- **`params`** lists the values that the provider gets, in order. `CODE=code` means that the provider calls the variable `CODE` and you call it `code`. Without `params`, each variable is sent under its own name.
- **`text`** sends normal text from your own line, with the variables in braces. Use it for the providers that have no templates: NikSMS, Magfa, and Raygan SMS.

Kavenegar, Melipayamak, Farapayamak, Payam Resan, Amoot, MsgWay, and Najva read the values by their order. For these providers, a template with two or more variables must have `params`. MsgWay has a separate field for a login code: the value named `code` goes there, and the others go in order.

### Limits of template values

Each provider refuses some values:

| Provider | Limits |
| --- | --- |
| `kavenegar` | 100 characters. No spaces in `token`, `token2`, and `token3`, five in `token10`, and eight in `token20`. No line breaks or underscores |
| `smsir` | 25 characters |
| `melipayamak`, `farapayamak` | No links, IP addresses, or email addresses. No `;`, because it separates the values |
| `farazsms` | The type and length that you chose for the variable in the panel |
| `najva` | No spaces in `token`, `token2`, and `token3`, and 100 bytes, which is 50 Persian letters. Four spaces in `token10` and eight in `token20` |
| `amoot` | No `,`, because it separates the values |
| `msgway` | Ten values of 40 characters, without links. The login code has 4 to 12 digits |
| `payamresan`, `ghasedak`, `ippanel`, `asanak`, `mediana` | The documentation has no rule |

When a provider refuses a value, the error has the reason. If failover is on, the next provider gets the message.

### Values with spaces

Kavenegar and Najva accept spaces only in some tokens. For a value such as a person's name, write `%token10` in the template and `token10=name` in `params`. Kavenegar also requires `%token` somewhere in the template.

When a value has more spaces than its token accepts, the package replaces them with no-break spaces (U+00A0), which look the same on a phone. A line break becomes a space. If Kavenegar refuses the value, the error tells you to use `%token10`.

## Templates in your database

You may keep the templates in a table of your own, so that an admin can change them without a new release. The package calls your function with the name of the template. If the function returns nothing, the package uses the template from the settings, so you can use both.

### Creating the table

The package doesn't create this table. For example, you may create a migration for a table named `sms_templates`, where each row is one provider's version of a template:

| Column | Type | Example |
| --- | --- | --- |
| `name` | String | `order`, the name that your code sends |
| `provider` | String | `kavenegar` |
| `template_id` | String, empty by default | `order-sent` |
| `params` | String, empty by default | `token=number,token10=name` |
| `text` | String, empty by default | `Order {number} was sent.` It is for a provider without templates |

Add a unique index on `name` and `provider` together.

### Reading the templates

Give the package a function that reads the rows:

```go
// models/sms_template.go
type SMSTemplate struct {
	Provider   string
	TemplateID string
	Params     string
	Text       string
}

func FindSMSTemplate(ctx context.Context, name string) (map[string]payamak.Template, error) {
	return cache.Remember(ctx, "sms-template:"+name, 10*time.Minute, func(ctx context.Context) (map[string]payamak.Template, error) {
		rows, err := db.Table("sms_templates").
			Select("provider", "template_id", "params", "text").
			Where("name", "=", name).
			Get[SMSTemplate](ctx)

		templates := map[string]payamak.Template{}
		for _, row := range rows {
			template := payamak.Template{ID: row.TemplateID, Text: row.Text}
			if row.Params != "" {
				template.Params = strings.Split(row.Params, ",")
			}
			templates[row.Provider] = template
		}

		return templates, err
	})
}
```

```go
// bootstrap/app.go
// In Options:
Packages: []laravel.Package{
	payamak.New(func(cfg *payamak.Config) {
		cfg.FindTemplate = models.FindSMSTemplate
	}),
},
```

```rust
// src/models/sms_template.rs
use std::collections::BTreeMap;

use laravel::db::{self, col};
use laravel::cache;
use laravel::prelude::*;
use laravel_payamak::{FindTemplate, Template};
use serde::{Deserialize, Serialize};

#[derive(db::FromRow, Serialize, Deserialize)]
struct SmsTemplate {
    provider: String,
    template_id: String,
    params: String,
    text: String,
}

pub struct SmsTemplates;

impl FindTemplate for SmsTemplates {
    async fn find(&self, name: &str) -> laravel::Result<BTreeMap<String, Template>> {
        let key = format!("sms-template:{name}");
        let rows: Vec<SmsTemplate> = cache::remember(&key, 10.minutes(), async || {
            db::table("sms_templates").filter(col("name").eq(name)).get().await
        })
        .await?;

        Ok(rows
            .into_iter()
            .map(|row| {
                let template = if row.text.is_empty() {
                    Template::id(row.template_id).params(row.params.split(',').filter(|param| !param.is_empty()))
                } else {
                    Template::text(row.text)
                };

                (row.provider, template)
            })
            .collect())
    }
}
```

```rust
// src/app.rs
// In with_providers:
providers.add(PayamakServiceProvider::new().with_templates(SmsTemplates));
```

```php
// app/Providers/AppServiceProvider.php
use Illuminate\Support\Facades\Cache;
use Illuminate\Support\Facades\DB;
use Negahi\Payamak\Facades\Payamak;

public function boot(): void
{
    Payamak::findTemplatesUsing(fn (string $name): array => Cache::remember(
        "sms-template:$name",
        now()->addMinutes(10),
        fn () => DB::table('sms_templates')->where('name', $name)->get()
            ->mapWithKeys(fn (object $row) => [$row->provider => [
                'id' => $row->template_id,
                'params' => $row->params === '' ? [] : explode(',', $row->params),
                'text' => $row->text,
            ]])
            ->all(),
    ));
}
```

### Caching

The function runs for every message that has a template, so the example caches its result for 10 minutes. When an admin saves a template, remove its key from the cache, and the change applies at once:

```go
cache.Forget(ctx, "sms-template:"+name)
```

```rust
cache::forget(&format!("sms-template:{name}")).await?;
```

```php
Cache::forget("sms-template:$name");
```

### Errors in stored templates

- A mistake in a row, such as letters in the number of an sms.ir template, gives an error when you send and not when the application starts. Let the admin send a test message after each change.
- If the database is down, you get its error and nothing is sent. The package doesn't fall back to the settings.
- The `fake` provider doesn't call your function. The log has the name of the template and its variables.
- The table has only the ID of the template and its values. You must still create the text in the provider's panel and have it approved, except when you use `text`.

## Accounts in your database

You may keep the providers' accounts in a table of your own, so that an admin can change the provider, a key, or the order of failover in a panel. The package calls your function once for each message or question and never keeps the result. A change applies to the next message, even under Octane or in a queue worker that is already running. If the function returns nothing, the package uses the settings.

### Creating the table

The package doesn't create this table. For example, you may create a migration for a table named `sms_accounts`:

| Column | Type | Example |
| --- | --- | --- |
| `position` | Whole number | `1`. The first account that is on sends the messages, and the next ones are its failover, in order |
| `provider` | String, unique | `kavenegar`, a name from the [providers](#providers), or [your own](#custom-providers) |
| `username` | String, empty by default | For the providers that need one |
| `key` | Text | The API key or the password, encrypted |
| `sender` | String, empty by default | `2000500666` |
| `low_credit` | Whole number, 0 by default | `500000`, for an [alert](#low-credit-alerts). 0 means no alert |
| `disabled` | Boolean, false by default | Turns the account off |

> [!WARNING]
> Encrypt the keys, as in the example below. Otherwise, anyone with a copy of your database can send messages from your account.

### Reading the accounts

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

### How stored accounts work

- They replace `PAYAMAK_PROVIDER`, `PAYAMAK_FAILOVER`, and the variables of each provider. The other settings, such as the timeout, still apply.
- A disabled account is skipped, even when your code names it with `via`. The first enabled account takes its place. You can still ask for the status of the messages that it sent.
- A mistake, such as an account without a key, gives an error when you send and not when the application starts. Let the admin send a test message after each change.
- If the database is down, you get its error and nothing is sent. The package doesn't fall back to the settings.
- If you cache the result, remove the key when an admin saves an account, and use a cache that all processes share.
- The hourly credit check is always in the schedule, and it asks only the accounts that have a `low_credit`.
- To use a [sandbox](#using-a-sandbox), return a `url` too.

## Voice calls

A voice call reads a text or a login code to the person who answers. Use it when a text message doesn't arrive, for example behind a "Call me with the code" button.

### Making a call

To read a text, use `Call`. To read a template, use `CallTemplate`:

```go
_, err := payamak.To(mobile).Call(ctx, "کد ورود شما چهار، هشت، دو، یک است.")
_, err = payamak.To(mobile).CallTemplate(ctx, "login-call", payamak.Vars{"code": "4821"})
```

```rust
laravel_payamak::to(mobile).call("کد ورود شما چهار، هشت، دو، یک است.").await?;
laravel_payamak::to(mobile).call_template("login-call", [("code", 4821)]).await?;
```

```php
Payamak::to($mobile)->call('کد ورود شما چهار، هشت، دو، یک است.');
Payamak::to($mobile)->callTemplate('login-call', ['code' => 4821]);
```

The receipt means that the provider accepted the call, not that someone answered it. A call doesn't need a sender.

### What each provider reads

Nine providers make calls, and each one accepts different content:

| Content | Providers |
| --- | --- |
| Any text | `kavenegar`, `ghasedak`, `melipayamak` |
| Only a code, such as `4821` | `farazsms`, `payamresan`, `ippanel`, `asanak`, `mediana` |
| Templates | `kavenegar`, `ghasedak`, `msgway` |

The documentation of the other seven has no voice calls: sms.ir, Farapayamak, NikSMS, Magfa, Amoot, Najva, and Raygan SMS. With failover on, a provider that can't make the call is skipped. If none of them can, nothing is sent, and the error has the reason for each provider.

### Login codes by voice

To read a login code through any of these providers, define a template with a version for each one:

```go
// bootstrap/app.go
// In Options:
Packages: []laravel.Package{
	payamak.New(func(cfg *payamak.Config) {
		cfg.Templates = map[string]map[string]payamak.Template{
			"login-call": {
				payamak.Kavenegar:   {ID: "login-call"}, // a template that the panel allows for calls
				payamak.FarazSMS:    {Text: "{code}"},   // this one reads only a code
				payamak.Melipayamak: {Text: "کُدِ وُرودِ شُما {code} اَست."},
			},
		}
	}),
},
```

```rust
// src/app.rs
// In with_config:
config.section_mut::<PayamakConfig>().templates = [(
    "login-call".to_owned(),
    [
        // A template that the panel allows for calls.
        ("kavenegar".to_owned(), Template::id("login-call")),
        // This one reads only a code.
        ("farazsms".to_owned(), Template::text("{code}")),
        ("melipayamak".to_owned(), Template::text("کُدِ وُرودِ شُما {code} اَست.")),
    ]
    .into(),
)]
.into();
```

```php
// config/payamak.php
'templates' => [
    'login-call' => [
        'kavenegar' => ['id' => 'login-call'],   // a template that the panel allows for calls
        'farazsms' => ['text' => '{code}'],      // this one reads only a code
        'melipayamak' => ['text' => 'کُدِ وُرودِ شُما {code} اَست.'],
    ],
],
```

### Rules of each provider

- **Kavenegar** reads only digits in the values of a call's template, and you must allow the template for calls in its panel.
- **Ghasedak** names the values `param1` to `param10`. One value needs no name. For more, set `params`, such as `param1=number`.
- **Melipayamak** needs vowel marks (<span dir="rtl">اعراب</span>) in the text to read it correctly.
- **FarazSMS and Payam Resan** accept codes of four to eight digits, and FarazSMS refuses a code that starts with 0. Generate codes that follow both rules.

To make a call from a [notification](#notifications-and-queues), return a call in place of a text:

```go
payamak.Message{Text: "4821", Voice: true}
```

```rust
Message::call("4821")
```

```php
Message::call('4821');
```

## Reports, credit, and scheduling

You may ask a provider about your messages and your account, or give it a message to send later. The [table of features](#reports-credit-and-more) shows which provider supports each of these.

### Scheduling a message

To send a text at a later time, pass the time to `At`:

```go
payamak.To(mobile).At(time.Now().Add(24*time.Hour)).Send(ctx, "فردا ساعت ده نوبت شماست.")
```

```rust
use laravel::time::{Dates, ToSpan};

let tomorrow = laravel::now().plus(1.day());
laravel_payamak::to(mobile).at(tomorrow).send("فردا ساعت ده نوبت شماست.").await?;
```

```php
Payamak::to($mobile)->at(now()->addDay())->send('فردا ساعت ده نوبت شماست.');
```

- Only text can be scheduled. For a template, give the provider a `text`.
- A provider that can't schedule messages is skipped, and failover continues with the next one. If none of them can, nothing is sent and you get an error.
- sms.ir accepts a time from one hour to 365 days ahead, and Najva from one minute ahead.

You can't cancel the message after the provider has it. To schedule a template, or to be able to cancel, delay a [queued notification](#notifications-and-queues). That works with every provider.

### Delivery reports

A receipt means that the provider accepted the message. To find out whether it reached the phone, ask for its status some time later:

```go
receipt, err := payamak.To(mobile).Send(ctx, text)
// Later, with the same receipt:
status, err := payamak.Status(ctx, receipt)
if status == payamak.DeliveryDelivered {
	// The phone has it.
}
```

```rust
use laravel_payamak::DeliveryStatus;

let receipt = laravel_payamak::to(mobile).send(text).await?;
// Later, with the same receipt:
if laravel_payamak::status(&receipt).await? == DeliveryStatus::Delivered {
    // The phone has it.
}
```

```php
use Negahi\Payamak\DeliveryStatus;

$receipt = Payamak::to($mobile)->send($text);
// Later, with the same receipt:
if (Payamak::status($receipt) === DeliveryStatus::Delivered) {
    // The phone has it.
}
```

| Status | What it means |
| --- | --- |
| `pending` | The provider still has the message, or it waits for its time |
| `sent` | The operator has the message |
| `delivered` | The phone got the message |
| `undelivered` | The operator had the message, and the phone didn't get it |
| `blocked` | The number's owner blocked messages like this one |
| `failed` | The message never went out, or was canceled |
| `unknown` | The provider doesn't know, or answered something that this package doesn't know |

To ask in another request, keep the provider and the ID of the receipt. The [stored messages](#stored-messages) and the [events](#events) have both. Kavenegar answers for 48 hours after the message, and Magfa for 24 hours.

Reports work for text and templates. The providers don't document whether they work for calls.

### Account credit

To read the credit of one provider, call `Credit` with its name:

```go
balance, err := payamak.Credit(ctx, payamak.Kavenegar)
// balance.Amount is 1500032, and balance.Unit is "rial".
```

```rust
let balance = laravel_payamak::credit("kavenegar").await?;
// balance.amount is 1500032, and balance.unit is "rial".
```

```php
$balance = Payamak::credit('kavenegar');
// $balance->amount is 1500032, and $balance->unit is "rial".
```

The amount is a whole number, and money is always in rials. The package converts the tomans of FarazSMS, and drops a fraction of a rial. Melipayamak and Farapayamak count messages, so their unit is `messages`. The unit is empty when the provider doesn't document it.

To read the credit of every provider that has a key, use `Credits`. A provider that doesn't answer has an error in place of its credit:

```go
credits, err := payamak.Credits(ctx)
for _, credit := range credits {
	// credit.Provider, credit.Balance, credit.Low(), and credit.Err when the provider didn't answer.
}
```

```rust
for credit in laravel_payamak::credits().await? {
    // credit.provider, credit.is_low(), and credit.result with the balance, or with the error.
}
```

```php
foreach (Payamak::credits() as $credit) {
    // $credit->provider, $credit->balance, $credit->isLow(), and $credit->error when the provider didn't answer.
}
```

The `payamak:credit` command prints the same list in the terminal:

```text
Provider    Credit        Alert at  Status
kavenegar   1500032 rial  500000    OK
smsir       120           200       Low
```

### Low-credit alerts

Set the amount at which you want an alert, for each provider that you want to watch:

```ini
# .env
KAVENEGAR_LOW_CREDIT=500000
SMSIR_LOW_CREDIT=200
PAYAMAK_LOW_CREDIT_NUMBERS=09121234567,09351234567
```

The amount is a whole number in the unit of [the provider's credit](#account-credit), which is rials for money. The package then runs `payamak:credit --alert` every hour. Your application's scheduler must be running, as for any scheduled task.

When the credit reaches the amount, two things happen:

- A warning goes to the log. To turn this off, set `PAYAMAK_LOW_CREDIT_LOG=false`.
- The numbers in `PAYAMAK_LOW_CREDIT_NUMBERS` get a text message. An empty account can't send it, so turn on [failover](#failover).

If none of the numbers gets the text, the next check sends it again. Otherwise, each alert is sent once, and again only after the credit has been above the amount in between. The cache remembers this, so use a cache that all processes share and not an in-memory one.

To send an email or another notification, listen for the `CreditLow` event and send [your own notification](#writing-the-notification):

```go
// listeners/tell_about_credit.go
func TellAboutCredit(ctx context.Context, e payamak.CreditLow) error {
	admin, err := model.Find[models.User](ctx, 1)
	if err != nil {
		return err
	}

	return notification.Queue(ctx, notifications.LowCredit{Provider: e.Provider, Left: e.Balance.Amount}, admin)
}

// Then add it to All in listeners/listeners.go:
// laravel.Listen(TellAboutCredit),
```

```rust
// src/listeners/tell_about_credit.rs
use laravel::event::{Event, listener};
use laravel_payamak::CreditLow;

use crate::models::User;
use crate::notifications::LowCredit;

#[listener]
pub async fn tell_about_credit(event: Event<CreditLow>) -> laravel::Result<()> {
    let admin = User::find_or_fail(1).await?;
    let notice = LowCredit { provider: event.provider.clone(), left: event.balance.amount };

    laravel::notification::to(&admin).queue(notice).await
}
```

```php
// app/Listeners/TellAboutCredit.php
namespace App\Listeners;

use App\Models\User;
use App\Notifications\LowCredit;
use Negahi\Payamak\Events\CreditLow;

class TellAboutCredit
{
    public function handle(CreditLow $event): void
    {
        User::find(1)?->notify(new LowCredit($event->provider, $event->balance->amount));
    }
}
```

### Received messages

To read the messages that people sent to your line, call `Received` in a scheduled task. Each call returns up to 100 messages:

```go
messages, err := payamak.Received(ctx, payamak.Kavenegar)
for _, message := range messages {
	// message.From is "09121234567", and message.Text is what the person wrote.
}
```

```rust
for message in laravel_payamak::received("kavenegar").await? {
    // message.from is "09121234567", and message.text is what the person wrote.
}
```

```php
foreach (Payamak::received('kavenegar') as $message) {
    // $message->from is "09121234567", and $message->text is what the person wrote.
}
```

> [!WARNING]
> Store every message that you get. Kavenegar, Najva, sms.ir, Payam Resan, and Amoot return each message only once.

FarazSMS, IPPanel, and Mediana return the newest messages again each time. Ghasedak and Magfa don't document which way they work. To skip the messages that you already have, compare their IDs. Every provider gives an ID except sms.ir, FarazSMS, and Magfa.

Kavenegar, Ghasedak, and Najva need your line in the `SENDER` variable.

### Errors of these requests

When the provider doesn't answer, you get a `*payamak.RequestError` in Go, an `Error::Request` in Rust, or a `RequestFailed` in PHP. It has the provider, the reason, and [the error code](#error-codes). These requests send nothing, so you may repeat them. There is no failover here, because only one provider knows the answer.

If the package can't ask a provider that question, you get an `InvalidError`, an `Error::Invalid`, or an `InvalidSettings`.

### Testing these requests

The [fake for tests](#testing) answers these requests too. Every message is `delivered` unless you set another status:

```go
sms.Report(payamak.DeliveryBlocked)                                      // the status of every message
sms.Credit(payamak.Balance{Amount: 5000, Unit: "rial"})                  // the credit of every provider
sms.Receive(payamak.ReceivedMessage{From: "09121234567", Text: "سلام"})  // a received message, given once
```

```rust
sms.report(DeliveryStatus::Blocked);  // the status of every message
sms.credit(balance);                  // the credit of every provider
sms.receive([message]);               // a received message, given once
```

```php
$sms->reportAs(DeliveryStatus::Blocked);  // the status of every message
$sms->setCredit($balance);                // the credit of every provider
$sms->receive($message);                  // a received message, given once
```

## Failover

With failover, a second provider sends the message when the first one can't. It is off until you list the next providers:

```ini
# .env
PAYAMAK_PROVIDER=kavenegar
PAYAMAK_FAILOVER=smsir,melipayamak
```

Each message goes to Kavenegar first. What happens next depends on the answer:

| What happened | Example | What the package does |
| --- | --- | --- |
| The provider refused the message | No credit, wrong key, too many requests | Tries the next provider |
| The provider couldn't be reached | It is down, or its address isn't found | Tries the next provider |
| The number is the problem | Wrong number, blacklist | Stops, because no provider should send it |
| The answer never came | Timeout, HTTP 500 | Asks the provider about the message where it can. Otherwise it stops, so nobody gets the message twice |

After a lost answer, the package can find out what happened at five providers. Kavenegar (for text) and FarazSMS recognize a repeated message, and Payam Resan, Ghasedak, and Magfa have a request that finds it.

For a login code, two copies are better than none. You may allow duplicates for one message, as in the last line of this example, or for every message with `PAYAMAK_ALLOW_DUPLICATES=true`:

```go
payamak.To(mobile).Via(payamak.SMSIR).Send(ctx, text)                          // sms.ir first
payamak.To(mobile).Failover(payamak.SMSIR, payamak.NikSMS).Send(ctx, text)     // then these two
payamak.To(mobile).Failover().Send(ctx, text)                                  // no failover
payamak.To(mobile).AllowDuplicates(true).Template(ctx, "login", vars)          // go on after a lost answer too
```

```rust
use laravel_payamak::to;

to(mobile).via("smsir").send(text).await?;                               // sms.ir first
to(mobile).failover(["smsir", "niksms"]).send(text).await?;              // then these two
to(mobile).without_failover().send(text).await?;                         // no failover
to(mobile).allow_duplicates(true).template("login", vars).await?;        // go on after a lost answer too
```

```php
Payamak::to($mobile)->via('smsir')->send($text);                      // sms.ir first
Payamak::to($mobile)->failover('smsir', 'niksms')->send($text);       // then these two
Payamak::to($mobile)->failover()->send($text);                        // no failover
Payamak::to($mobile)->allowDuplicates()->template('login', $vars);    // go on after a lost answer too
```

A template goes only through the providers that have a version of it, so define one for each failover provider. The log has a warning for each provider that fails, with the reason and [the error code](#error-codes), but without the number.

## Error handling

A message can fail in three ways, and each one needs a different response:

- **Invalid:** the number, the text, or the template is wrong. No provider was asked.
- **Not sent:** no provider sent the message. The error has the reason of each provider, and it is safe to try again. If `recipient` is true, the number is the problem.
- **Unconfirmed:** a provider may have sent the message. If you try again, the person may get it twice.

```go
_, err := payamak.To(mobile).Send(ctx, text)
if _, ok := errors.AsType[*payamak.InvalidError](err); ok {
	// The number, the text, or the template is wrong. No provider was asked.
} else if failed, ok := errors.AsType[*payamak.FailedError](err); ok && failed.Recipient {
	// The number doesn't exist, or its owner blocked messages like this one.
} else if ok {
	// No provider sent it. failed.Attempts has each one's reason, and trying again is safe.
} else if _, ok := errors.AsType[*payamak.UnconfirmedError](err); ok {
	// A provider may have sent it. Trying again could send it twice.
}
```

```rust
use laravel_payamak::Error;

match laravel_payamak::to(mobile).send(text).await {
    Ok(receipt) => println!("sent by {}", receipt.provider),
    // The number, the text, or the template is wrong. No provider was asked.
    Err(Error::Invalid(reason)) => println!("{reason}"),
    // The number doesn't exist, or its owner blocked messages like this one.
    Err(Error::Failed { recipient: true, .. }) => println!("check the number"),
    // No provider sent it. Each attempt has a reason, and trying again is safe.
    Err(Error::Failed { attempts, .. }) => println!("{attempts:?}"),
    // A provider may have sent it. Trying again could send it twice.
    Err(error) => println!("{error}"),
}
```

```php
use Negahi\Payamak\Exceptions\InvalidMessage;
use Negahi\Payamak\Exceptions\SendFailed;
use Negahi\Payamak\Exceptions\SendUnconfirmed;

try {
    Payamak::to($mobile)->send($text);
} catch (InvalidMessage $e) {
    // The number, the text, or the template is wrong. No provider was asked.
} catch (SendFailed $e) {
    // No provider sent it. $e->attempts has each one's reason, and trying again is safe.
    // $e->recipient is true when the number doesn't exist or its owner blocked messages like this one.
} catch (SendUnconfirmed $e) {
    // A provider may have sent it. Trying again could send it twice.
}
```

A request can take up to 10 seconds, which you may change with `PAYAMAK_TIMEOUT`. With failover, each provider has its own 10 seconds. Queue the messages that a page doesn't need to wait for.

### Error codes

Each attempt has a `reason`, which is the provider's own text for a person to read. For your own texts and alerts, use its `failure`:

| Code | What happened |
| --- | --- |
| `unreachable` | The provider couldn't be reached, or it said that it is down or busy |
| `rate_limited` | Too many requests or messages for now |
| `no_credit` | The account doesn't have enough credit |
| `invalid_key` | The key, the username, or the password is wrong |
| `template_missing` | The provider doesn't have the template, or hasn't approved it |
| `refused` | The number is the problem |
| `no_answer` | The answer never came or can't be read, so the message may have been sent |
| `rejected` | Another reason, such as a wrong sender line. The `reason` says which |

For example, you may report an account that has no credit:

```go
for _, attempt := range failed.Attempts {
	if attempt.Failure == payamak.FailureNoCredit {
		slog.ErrorContext(ctx, "Charge the account.", "provider", attempt.Provider)
	}
}
```

```rust
for attempt in &attempts {
    if attempt.failure == Failure::NoCredit {
        println!("charge the account at {}", attempt.provider);
    }
    // attempt.failure.as_str() is "no_credit", such as for a key in your translations.
}
```

```php
use Negahi\Payamak\Failure;

foreach ($e->attempts as $attempt) {
    if ($attempt->failure === Failure::NoCredit) {
        Log::error('Charge the account.', ['provider' => $attempt->provider]);
    }
    // $attempt->failure->value is "no_credit", such as for a key in your translations.
}
```

The codes come from the documentation of each provider. If a provider has no separate code for a problem, such as an empty account, you get `rejected`.

When failover sends the message, you get no error. The [`MessageSent`](#events) event has the attempts that failed before it, so you can still find an account that ran out of credit.

## Notifications and queues

The package adds a `payamak` channel to Laravel's notifications, so you can send a text message from a queue.

### Routing notifications

First, tell the channel where to find a user's number:

```go
// models/user.go
func (u User) SMSNumber() string {
	return u.Mobile
}
```

```rust
// src/models/user.rs
use laravel::notification::Receives;
use laravel_payamak::Payamak;

impl Receives<Payamak> for User {
    fn route(&self) -> Option<String> {
        self.mobile.clone()
    }
}
```

```php
// app/Models/User.php
public function routeNotificationForPayamak(): ?string
{
    return $this->mobile;
}
```

### Writing the notification

Then return a text or a template from the notification:

```go
// notifications/order_sent.go
type OrderSent struct {
	Number string
}

func (n OrderSent) Messages(ctx context.Context, user models.User) (notification.Messages, error) {
	return notification.Messages{Channels: []any{
		payamak.Message{Text: "سفارش " + n.Number + " ارسال شد."},
		// Or a template: payamak.Message{Template: "order", Vars: payamak.Vars{"number": n.Number}}
	}}, nil
}
```

```rust
// src/notifications.rs
use laravel_payamak::{Message, Payamak};
use serde::{Deserialize, Serialize};

use crate::models::User;

#[derive(Clone, Serialize, Deserialize)]
pub struct OrderSent {
    pub number: String,
}

#[laravel::notification]
impl OrderSent {
    #[via(Payamak)]
    fn payamak(&self, _user: &User) -> Message {
        // Or a template: Message::template("order", [("number", &self.number)])
        Message::text(format!("سفارش {} ارسال شد.", self.number))
    }
}
```

```php
// app/Notifications/OrderSent.php
namespace App\Notifications;

use Illuminate\Bus\Queueable;
use Illuminate\Contracts\Queue\ShouldQueue;
use Illuminate\Notifications\Notification;
use Negahi\Payamak\Message;

class OrderSent extends Notification implements ShouldQueue
{
    use Queueable;

    public function __construct(private string $number) {}

    public function via(object $notifiable): array
    {
        return ['payamak'];
    }

    public function toPayamak(object $notifiable): Message
    {
        // Or a template: Message::template('order', ['number' => $this->number])
        return Message::text("سفارش {$this->number} ارسال شد.");
    }
}
```

### Sending the notification

Send it as you send any other notification:

```go
err := notification.Queue(ctx, notifications.OrderSent{Number: "1405"}, user)
```

```rust
laravel::notification::to(&user).queue(OrderSent { number: "1405".into() }).await?;
```

```php
$user->notify(new OrderSent('1405'));
```

### Queue behavior

- To send without a queue, use `notification.Send` in Go or `.send()` in Rust. In PHP, remove `ShouldQueue` from the class.
- A user without a number is skipped.
- In PHP, you may send to a number that has no user: `Notification::route('payamak', '09121234567')->notify(...)`.
- The queue tries again only after a failure that is safe to repeat. After a lost answer it doesn't try again, and PHP reports the exception and finishes the job.

## The fake provider

`PAYAMAK_PROVIDER=fake` is the default. It sends nothing, costs nothing, and writes every message to the log. During development, ask for a login code in your application and read it in the log.

To read the messages in a page, publish [the table and the page](#stored-messages).

You may also make the fake provider fail, to see what your application does:

```ini
# .env
PAYAMAK_FAKE_RESULT=failed        # no provider sent it
PAYAMAK_FAKE_RESULT=unconfirmed   # the answer never came
```

## Testing

### Asserting that a message was sent

In a test, replace the providers with the fake. It makes no request, and you can check what your application sent:

```go
// tests/feature/orders_test.go
func TestAnOrderSendsAMessage(t *testing.T) {
	client := laraveltest.New(t, bootstrap.Options())
	sms := payamaktest.New(t, client)

	client.Post("/orders", order).AssertOK()

	sms.AssertSentCount(1)
	sms.AssertSent(func(sent payamaktest.Sent) bool {
		return sent.To == "09121234567" && sent.Message.Template == "order"
	})
}
```

```rust
// tests/orders.rs
use laravel::testing::prelude::*;

#[laravel::test]
async fn an_order_sends_a_message(app: Application) {
    let sms = laravel_payamak::fake().await;

    app.post("/orders").await.assert_ok();

    sms.assert_sent_count(1)
        .assert_sent(|sent| sent.to == "09121234567" && sent.message.template.as_deref() == Some("order"));
}
```

```php
// tests/Feature/OrdersTest.php
use Negahi\Payamak\Facades\Payamak;
use Negahi\Payamak\Testing\SentMessage;

public function test_an_order_sends_a_message(): void
{
    $sms = Payamak::fake();

    $this->post('/orders', $order)->assertOk();

    $sms->assertSentCount(1)
        ->assertSent(fn (SentMessage $sent) => $sent->to === '09121234567' && $sent->message->template === 'order');
}
```

A wrong number or template still fails, as in production. In Go, import `github.com/spirket/laravel-payamak/payamaktest`.

### Testing failover

You may make one provider fail, to test what your application does next:

| Go | Rust | PHP | Result |
| --- | --- | --- | --- |
| `sms.Fail("kavenegar")` | `sms.fail_at("kavenegar")` | `$sms->fail('kavenegar')` | Kavenegar refuses messages, and failover goes on |
| `sms.FailWith(payamak.FailureNoCredit, "kavenegar")` | `sms.fail_at_with("kavenegar", Failure::NoCredit)` | `$sms->failWith(Failure::NoCredit, 'kavenegar')` | The same, with [the code of a failure](#error-codes) |
| `sms.Refuse("kavenegar")` | `sms.refuse_at("kavenegar")` | `$sms->refuse('kavenegar')` | Kavenegar says that the number is the problem |
| `sms.LoseAnswer("kavenegar")` | `sms.lose_answer_at("kavenegar")` | `$sms->loseAnswer('kavenegar')` | Kavenegar's answer never comes |
| `sms.Fail()` | `sms.fail()` | `$sms->fail()` | Every provider fails. The methods above work this way too |
| `sms.Work()` | `sms.work()` | `$sms->work()` | Every provider works again |

### Inspecting the messages

| Go | Rust | PHP | Result |
| --- | --- | --- | --- |
| `sms.Sent()` | `sms.sent()` | `$sms->sent()` | The messages, with the provider of each |
| `sms.AssertNothingSent()` | `sms.assert_nothing_sent()` | `$sms->assertNothingSent()` | Fails the test if a message was sent |

## Custom providers

If the package doesn't have your provider, you may add it. Failover, templates, and tests work with it too.

### Writing the provider

A provider has one method, which sends a message and returns its ID:

```go
// bootstrap/app.go
// In Options:
Packages: []laravel.Package{
	payamak.New(func(cfg *payamak.Config) {
		cfg.Providers = map[string]payamak.Provider{
			"mypanel": payamak.ProviderFunc(func(ctx context.Context, d payamak.Delivery) (string, error) {
				res, err := httpclient.JSON(map[string]string{"to": d.To, "text": d.Text}).Post(ctx, "https://sms.example.com/send")
				if err != nil {
					return "", err // It may have been sent.
				}
				if res.ClientError() {
					return "", payamak.Rejected(res.Text()) // It wasn't sent, so failover goes on.
				}

				return res.Text(), nil // The provider's number for the message.
			}),
		}
	}),
},
```

```rust
// src/my_panel.rs
use laravel::http::client;
use laravel_payamak::{Delivery, Failure, Provider, ProviderError};

pub struct MyPanel;

impl Provider for MyPanel {
    async fn send(&self, delivery: &Delivery) -> Result<String, ProviderError> {
        // `?` knows whether a request without an answer may have been sent.
        let response = client::post("https://sms.example.com/send")
            .form([("to", &delivery.to), ("text", &delivery.text)])
            .send()
            .await?;
        if response.client_error() {
            // It wasn't sent, so failover goes on.
            return Err(ProviderError::Rejected(Failure::Rejected, response.text().into_owned()));
        }

        Ok(response.text().into_owned()) // The provider's number for the message.
    }
}
```

```rust
// src/app.rs
// In with_providers:
providers.add(PayamakServiceProvider::new().with_provider("mypanel", MyPanel));
```

```php
// app/Sms/MyPanel.php
namespace App\Sms;

use Illuminate\Support\Facades\Http;
use Negahi\Payamak\Contracts\Provider;
use Negahi\Payamak\Delivery;
use Negahi\Payamak\Result;

class MyPanel implements Provider
{
    public function send(Delivery $delivery): Result
    {
        // An exception here means that the message may have been sent.
        $response = Http::post('https://sms.example.com/send', ['to' => $delivery->to, 'text' => $delivery->text]);

        return $response->clientError()
            ? Result::rejected($response->body())  // It wasn't sent, so failover goes on.
            : Result::sent($response->body());     // The provider's number for the message.
    }
}
```

```php
// app/Providers/AppServiceProvider.php
use App\Sms\MyPanel;
use Negahi\Payamak\Facades\Payamak;

public function boot(): void
{
    Payamak::extend('mypanel', fn () => new MyPanel);
}
```

What you return decides what happens next:

- **The ID:** the message was sent.
- **Rejected:** the message wasn't sent, and failover continues. You may add [an error code](#error-codes): `payamak.Rejected(reason, payamak.FailureNoCredit)` in Go, `ProviderError::Rejected(Failure::NoCredit, reason)` in Rust, or `Result::rejected($reason, Failure::NoCredit)` in PHP.
- **Refused:** the number is the problem, and failover stops. Return `payamak.Refused(...)`, `ProviderError::Refused(...)`, or `Result::refused(...)`.
- **Any other error:** the message may have been sent, so it is unconfirmed.

### Using the provider

Set `PAYAMAK_PROVIDER=mypanel`, or add the name to `PAYAMAK_FAILOVER`. For a template, the `text` of the delivery is empty, and the delivery has the template and its params.

### Supporting voice calls

To support [voice calls](#voice-calls), add a `Call` method in Go (`payamak.Caller`), or implement `Negahi\Payamak\Contracts\Caller` in PHP. In Rust, set `const CALLS: bool = true` and check `delivery.voice` in `send`. Without this, calls skip your provider.

## Events

The package dispatches an event after each message, so you can log it or tell someone:

- **`MessageSent`** has the number, the message, the receipt, and the attempts that failed before it.
- **`MessageFailed`** has the number, the message, and the error.
- **`CreditLow`** is dispatched when [an account runs low](#low-credit-alerts).

For example, this listener writes each failure to the log:

```go
// listeners/log_failed_message.go
func LogFailedMessage(ctx context.Context, e payamak.MessageFailed) error {
	slog.ErrorContext(ctx, "A text message failed.", "error", e.Err)

	return nil
}

// Then add it to All in listeners/listeners.go:
// laravel.Listen(LogFailedMessage),
```

```rust
// src/listeners/log_failed_message.rs
use laravel::event::{Event, listener};
use laravel_payamak::MessageFailed;

#[listener]
pub async fn log_failed_message(event: Event<MessageFailed>) {
    println!("a text message failed: {}", event.error);
}
```

```php
// app/Listeners/LogFailedMessage.php
namespace App\Listeners;

use Illuminate\Support\Facades\Log;
use Negahi\Payamak\Events\MessageFailed;

class LogFailedMessage
{
    // Laravel 11 and later find this by itself. In Laravel 10, list it in EventServiceProvider.
    public function handle(MessageFailed $event): void
    {
        Log::error('A text message failed.', ['error' => $event->exception->getMessage()]);
    }
}
```

If a listener fails, its error is reported, and the message isn't affected.

## Stored messages

The package can keep every message in a table, for reports or for a page that shows the messages during development. This is off by default, and you publish the files that you need.

### Publishing the files

| | PHP | Go and Rust |
| --- | --- | --- |
| **Migrations** | `php artisan vendor:publish --tag=payamak-migrations` | `laravel payamak:publish migrations` |
| **Page** | `php artisan vendor:publish --tag=payamak-views` | `laravel payamak:publish views` |
| **Settings** | `php artisan vendor:publish --tag=payamak-config` | In code |

These commands copy the files into your application, where you may change them. A file that already exists isn't changed.

### Storing messages

1. Publish the migrations and run `migrate`.
2. Set `PAYAMAK_STORE=true` in `.env`.

The table has these columns:

| Column | Content |
| --- | --- |
| `to` | The number |
| `text`, `template`, `vars` | What was sent |
| `voice` | Whether it was a voice call |
| `status` | `sent`, `failed`, or `unconfirmed`. `sent` means that the provider accepted the message |
| `provider`, `provider_id` | The provider that sent it, and its ID there |
| `error` | Why it failed |
| `created_at` | The time, in UTC |

> [!WARNING]
> The table has your users' numbers and login codes. Delete old rows on a schedule.

For example, this deletes the rows that are older than 90 days. It runs every hour, so there are only a few to delete each time:

```go
// In laravel.Options of your main.go. It needs "go.laravel.com/schedule" and "go.laravel.com/db".
Schedule: func(_ context.Context, s *schedule.Schedule) {
	s.Call("delete-old-messages", func(ctx context.Context) error {
		_, err := db.Table("payamak_messages").Where("created_at", "<", time.Now().UTC().AddDate(0, 0, -90)).Delete(ctx)

		return err
	}).Hourly()
},
```

```rust
use laravel::db::{self, col};
use laravel::time::ToSpan;

// In the ApplicationBuilder of your application:
.with_schedule(|schedule, _| {
    schedule.call(|| async {
        let old = (laravel::now() - 90.days()).timestamp();
        db::table("payamak_messages").filter(col("created_at").lt(old)).delete().await?;

        laravel::Result::Ok(())
    }).hourly();
})
```

```php
// routes/console.php
Schedule::call(fn () => DB::table('payamak_messages')->where('created_at', '<', now('UTC')->subDays(90))->delete())->hourly();
```

`created_at` has an index, so this stays fast in a large table. If the table already has millions of old rows, first delete them in parts, such as one month at a time.

If you look for a message by `provider_id`, for example to save its [delivery report](#delivery-reports), add an index on that column in a migration of your own.

### Messages as JSON

The package has a handler that returns the newest 50 stored messages. It adds no route for the handler, so choose the address yourself:

```go
// routes/web.go
if cfg.App.Env == config.Local {
	route.Get("/payamak", payamak.Inbox)
}
```

```rust
// src/app.rs
// In with_routing(|routing, config| ...):
if config.app.env.is_local() {
    routing.web(|route| {
        route.get("/payamak", laravel_payamak::inbox);
    });
}
```

```php
// routes/web.php
use Negahi\Payamak\Http\Inbox;

if (app()->isLocal()) {
    Route::get('/payamak', Inbox::class);
}
```

The response looks like this:

```json
{
  "data": [
    {
      "id": 2,
      "to": "09121234567",
      "text": null,
      "template": "login",
      "vars": { "code": "4821" },
      "voice": false,
      "status": "sent",
      "provider": "fake",
      "provider_id": "7624965352755521",
      "error": null,
      "created_at": "2026-12-26T09:41:07Z"
    }
  ]
}
```

> [!WARNING]
> The messages may have login codes. Add this route only in local development, as in the example, or behind a login that only your team has.

### The messages page

You may publish a page that shows these messages and updates by itself. Add its route beside the one above. The page reads the messages from `/payamak`, which is a constant in the published file:

```go
// routes/web.go
route.View("/payamak/page", "payamak.inbox", nil)
```

```rust
// src/app.rs
route.view("/payamak/page", "payamak.inbox");
```

```php
// routes/web.php
Route::view('/payamak/page', 'vendor.payamak.inbox');
```

## Configuration

Set these variables in `.env`:

| Variable | Default | What it does |
| --- | --- | --- |
| `PAYAMAK_PROVIDER` | `fake` | The first provider |
| `PAYAMAK_FAILOVER` | Empty | The next providers, separated by commas. Failover is off when this is empty |
| `PAYAMAK_ALLOW_DUPLICATES` | `false` | Continue after a lost answer, even if the message may arrive twice |
| `PAYAMAK_TIMEOUT` | `10` | The longest time for one request, in seconds |
| `PAYAMAK_FAKE_RESULT` | `sent` | What the fake provider answers: `sent`, `failed`, or `unconfirmed` |
| `PAYAMAK_LOW_CREDIT_LOG` | `true` | Write a warning to the log when the [credit is low](#low-credit-alerts) |
| `PAYAMAK_LOW_CREDIT_NUMBERS` | Empty | The numbers that get a text message about it, separated by commas |
| `PAYAMAK_STORE` | `false` | Keep the messages in [the table that you published](#stored-messages) |

The variables of each provider are in [Providers](#provider-variables). Each provider may also have `<PROVIDER>_LOW_CREDIT`, such as `KAVENEGAR_LOW_CREDIT`.

You may also change the settings in code: in `payamak.New(func(cfg *payamak.Config) { ... })` in Go, in the `PayamakConfig` section in Rust, and in `config/payamak.php` in PHP.

The package reads the settings again for each message. [Accounts from your database](#accounts-in-your-database) take priority over the variables.

## Going to production

Before you send messages to real users:

1. Set the real provider, and send a message to your own phone: one text, and each template.
2. Do the same with each failover provider, with `Via`, `via`, or `->via()`. If you use voice calls, test one with each provider too.
3. Turn on [low-credit alerts](#low-credit-alerts).
4. Limit how often a person can ask for a login code, as below.

If a provider gives an answer that the package can't read, the message counts as unconfirmed. Please [open an issue](https://github.com/spirket/laravel-payamak/issues) with the answer, but without your key.

### Rate limiting login codes

Anyone can empty your account by asking for codes for many numbers. The package sees only the number, so your application must set the limit, with Laravel's rate limiter:

```go
// In the handler that sends the code:
if _, err := rate.Attempt(r, "code:ip:"+r.IPNetwork(), rate.PerHour(30)); err != nil {
	return web.Fail(err)
}
if _, err := rate.Attempt(r, "code:mobile:"+mobile, rate.PerHour(5)); err != nil {
	return web.Fail(err)
}
_, err := payamak.To(mobile).Template(r, "login", payamak.Vars{"code": code})
```

```rust
// In the handler that sends the code:
use laravel::rate_limit::{self, Limit};

rate_limit::attempt(&format!("code:ip:{}", request.ip_network()), Limit::per_hour(30)).await??;
rate_limit::attempt(&format!("code:mobile:{mobile}"), Limit::per_hour(5)).await??;
laravel_payamak::to(mobile).template("login", [("code", code)]).await?;
```

```php
// In the controller that sends the code:
use Illuminate\Support\Facades\RateLimiter;

abort_unless(RateLimiter::attempt('code:ip:'.$request->ip(), 30, fn () => true, 3600), 429);
abort_unless(RateLimiter::attempt("code:mobile:$mobile", 5, fn () => true, 3600), 429);
Payamak::to($mobile)->template('login', ['code' => $code]);
```

- The first limit is for the person who asks, and the second one protects the owner of a number. Change 30 and 5 to values that fit your application. Many people on a mobile network share one IP address, so don't make the first limit too small.
- Convert the number to the form `09121234567` before you check the limit. Otherwise, each way of writing it has its own count.
- Behind a load balancer or a CDN, configure Laravel's trusted proxies. Otherwise, every visitor has the same IP address.

## Migrating from kavenegar/laravel

If your application sends its messages through `kavenegar/laravel`, you can keep your Kavenegar account, your line, and the templates in its panel. Only the code changes. Both packages can be installed together, so you can move one message at a time.

### Moving the key

Install this package, and copy the key from `config/kavenegar.php` to `.env`. The sender that you gave to each call is now a setting:

```ini
PAYAMAK_PROVIDER=kavenegar
KAVENEGAR_API_KEY=your-key
KAVENEGAR_SENDER=2000500666
```

### Changing the send

```php
// Before
use Kavenegar\Exceptions\ApiException;
use Kavenegar\Exceptions\HttpException;

try {
    $result = Kavenegar::Send('2000500666', '09121234567', 'سفارش شما ارسال شد.');
    $id = $result[0]->messageid;
} catch (ApiException|HttpException $e) {
    report($e);
}
```

```php
// After
use Negahi\Payamak\Exceptions\SendFailed;
use Negahi\Payamak\Exceptions\SendUnconfirmed;
use Negahi\Payamak\Facades\Payamak;

try {
    $receipt = Payamak::to('09121234567')->send('سفارش شما ارسال شد.');
    $id = $receipt->id;
} catch (SendFailed $e) {
    report($e); // It wasn't sent, so trying again is safe.
} catch (SendUnconfirmed $e) {
    report($e); // It may have been sent. Trying again could send it twice.
}
```

An array of numbers becomes [`sendEach`](#one-text-to-many-numbers), which gives a result for each number. The package sends only to Iranian mobile numbers.

### Changing the templates

Kavenegar's templates stay in its panel. Give each one a name of your own in `config/payamak.php`, with the token of each value. If you don't have this file yet, run `php artisan vendor:publish --tag=payamak-config`:

```php
// config/payamak.php
'templates' => [
    'login' => [
        'kavenegar' => ['id' => 'login-code', 'params' => ['token=code']],
    ],
    'order' => [
        'kavenegar' => ['id' => 'order-sent', 'params' => ['token=number', 'token10=name']],
    ],
],
```

```php
// Before
Kavenegar::VerifyLookup($mobile, '4821', null, null, 'login-code');

// After
Payamak::to($mobile)->template('login', ['code' => 4821]);
```

If you used `call` as the type, use [`callTemplate`](#voice-calls) in place of `template`.

### Changing the notifications

| `kavenegar/laravel` | This package |
| --- | --- |
| A notification that extends `KavenegarBaseNotification` | A usual notification of Laravel, with `['payamak']` in `via` |
| `toKavenegar()` | `toPayamak()` |
| `(new KavenegarMessage('...'))` | `Message::text('...')` |
| `->verifyLookup('order-sent', [...])` | `Message::template('order', [...])` |
| `routeNotificationForKavenegar()` | `routeNotificationForPayamak()` |

[Notifications and queues](#notifications-and-queues) has a whole example.

### After the move

When no code uses the old package, run `composer remove kavenegar/laravel`. You can then use what needs no change in your code:

- Add a second provider to [failover](#failover), so that a message goes through it when Kavenegar refuses it.
- Use [the fake provider](#testing) in tests, so that no message is sent.

## Upgrading

The [changelog](https://github.com/spirket/laravel-payamak/blob/main/CHANGELOG.md) has every change. These versions need a change in your application:

### Upgrading to 0.5

- **Stored messages:** publish the migrations and set `PAYAMAK_STORE=true`, because the package no longer creates the table. Keep the names of the files, so that a database that has already run them doesn't run them again.
- **The messages page:** publish the page and add [its two routes](#messages-as-json). The `PAYAMAK_INBOX` variable no longer exists.
- **Credit in rials:** the credit of FarazSMS is now in rials, so multiply `FARAZSMS_LOW_CREDIT` by ten. The amount of a balance is an `int64` in Go, an `i64` in Rust, and an `int` in PHP.
- **Rust:** `ProviderError::Rejected` has a `Failure` before its text, `credits()` returns a `Result`, and `PayamakConfig::store` is a `bool`. `Account`, `Attempt`, `Error::Request`, and `MessageSent` have new fields.

### Upgrading to 0.4

- **PHP:** if you published `config/payamak.php`, copy the `low_credit` lines of the package's file into your accounts.
- **NikSMS:** if you set your own `URL`, remove `/api/v2` from it.
- **Rust:** `Account` and `PayamakConfig` have new fields.

## Security notes

- The errors and the logs of the package never have your keys or the number of the recipient. The exception is the `fake` provider, which writes the message to the log.
- Some providers take the key in an unusual place. Kavenegar takes it in the URL, and Najva takes both the key and the message there. Melipayamak, Farapayamak, NikSMS, Asanak, and Payam Resan take it in the body of the request. If a proxy of yours logs outgoing requests, exclude these addresses.
- To report a vulnerability, see [SECURITY.md](https://github.com/spirket/laravel-payamak/blob/main/SECURITY.md).

## License

A [Spirket](https://spirket.github.io) package, made by [Morteza Negahi](https://github.com/m-negahi). [MIT](LICENSE).
