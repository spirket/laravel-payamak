# Laravel Payamak: Iranian SMS for PHP, Golang, and Rust

Text messages through Kavenegar, sms.ir, Melipayamak, Farapayamak, FarazSMS, Payam Resan, NikSMS, Ghasedak, Magfa, IPPanel, Asanak, Amoot, MsgWay, Najva, Mediana, and Raygan SMS, for [Laravel Go](https://github.com/laravel/go-framework), [Laravel Rust](https://github.com/laravel/rust-framework), and [Laravel for PHP](https://github.com/laravel/framework), versions 10 to 13. [راهنمای فارسی](README.fa.md)

- **One way to send** through 16 providers. Change the provider in `.env`, not in the code.
- **Failover that you can turn on.** When a provider refuses a message or is down, the next one sends it. A message that may have been sent already isn't sent again.
- **A fake provider for development**, and a page that you can publish to read a login code without a phone.
- **Nothing by itself:** the package makes no table, route, or page in your application. You publish what you want.
- **Accounts from your database**, so an admin changes a provider or a key and it works at once.
- **A code for every failure**, such as `no_credit`, for your own text and alerts.
- **Templates** with one name for every provider, from the settings or from your database.
- **Voice calls** that read a login code, through nine of the providers.
- **Delivery reports, credit, received messages, and sending later**, wherever the provider's documentation allows it.
- **An alert when the credit runs low**, in the log, as a text message, or as your own notification.
- **One text to many numbers**, with a result for each.
- **Notifications, queues, events, and a fake for tests**, with failures that you can turn on.
- **Your own provider** works with all of this too.
- **The same behavior in all three languages**, tested on the same requests and answers.

## Contents

[Install](#install) · [Send a message](#send-a-message) · [Providers](#providers) · [What each provider can do](#what-each-provider-can-do) · [Templates](#templates-and-login-codes) · [Templates in your database](#templates-in-your-database) · [Accounts in your database](#accounts-in-your-database) · [Voice calls](#voice-calls) · [Reports, credit, and sending later](#reports-credit-and-sending-later) · [Failover](#failover) · [Errors](#errors) · [Notifications and queues](#notifications-and-queues) · [The fake provider](#the-fake-provider) · [Tests](#tests) · [Your own provider](#your-own-provider) · [Events](#events) · [Stored messages](#stored-messages) · [Settings](#settings) · [Before you go live](#before-you-go-live) · [Good to know](#good-to-know)

## Install

| | |
| --- | --- |
| **Go** | `go get github.com/spirket/laravel-payamak` |
| **Rust** | `cargo add laravel-payamak` |
| **PHP** | `composer require spirket/laravel-payamak` |

Laravel for PHP finds the package by itself, so there is nothing more to add. In Go and Rust, add it to the application:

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

The package makes no table, and it adds no route and no page. To see the messages in a page, or to keep a report of them, [publish what you need](#stored-messages).

Without any setting, the provider is `fake` and nothing is really sent. For real messages, set a provider in `.env`, or [keep the accounts in your database](#accounts-in-your-database):

```ini
# .env
PAYAMAK_PROVIDER=kavenegar
KAVENEGAR_API_KEY=your-key
KAVENEGAR_SENDER=2000500666
```

## Send a message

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

The number can be typed in any way: `09121234567`, `+98 912 123 4567`, `00989121234567`, or `۰۹۱۲۱۲۳۴۵۶۷`. Only Iranian mobile numbers work.

### One text to many numbers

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

- Each number has its own result, its own row in the [stored messages](#stored-messages), and its own [event](#events). A number that is there twice gets the text once.
- Seven providers get the numbers in one request, up to 200 at a time. The others get a request for each number. The [table of providers](#reports-credit-and-more) says which.
- With [failover](#failover), the next provider gets only the numbers that weren't sent.
- With thousands of numbers, do this in a queued job, because each request takes time. A job that runs again sends to every number again, so don't let it retry.
- This is for text. For a template, queue a [notification](#notifications-and-queues) for each number.

## Providers

### Variables of each provider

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

### The sender line

The sender is your line's number. An application that sends only templates doesn't need one, except at FarazSMS, IPPanel, and Najva. Najva also needs your server's IP address in its panel. The application doesn't start, or in PHP doesn't send, when the chosen provider has no key.

### Using a sandbox

A provider's sandbox has another address:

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

## What each provider can do

### Through this package

This is what the package can do with each provider. A ✓ means that it works through the package, and a — means that it doesn't.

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

- **Spaces in a template's value:** a ✓ means that we found no rule against spaces. The other limits are in [What a value can have](#what-a-value-can-have).
- **A message after a lost answer:** when an answer never comes, the package can find out whether the message was sent. For Kavenegar this works for text, and not for templates.

### Reports, credit, and more

This works through the package too. How to use it is in [Reports, credit, and sending later](#reports-credit-and-sending-later).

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

- **Not shown by the provider:** Asanak's documentation doesn't show the answer for a delivery report, and the documentation of Melipayamak, Farapayamak, NikSMS, and Raygan SMS doesn't show it for received messages, so the package can't read them.
- **NikSMS and Amoot** don't show every answer either. We found the rest in public code that uses them. NikSMS says that a message was sent, and never that the phone got it.
- **Sending later** needs a time that both sides read the same way. FarazSMS, Asanak, Amoot, and Mediana don't document the format or the time zone, so the package skips them.
- **Many at once:** the numbers go in one request. With a —, the package makes a request for each number, so [sending to many numbers](#one-text-to-many-numbers) still works. Some of these providers can take many numbers too, but give one ID for all of them, and a delivery report needs one for each. MsgWay sends no text.

### Only at the provider

For these, use the provider's panel or its API:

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

We read the documentation in December 2026, and providers change it.

## Templates and login codes

Providers send templates (<span dir="rtl">پترن</span>) from their own lines, faster than normal text and to numbers that blocked advertising.

### Naming your templates

Make the template in the provider's panel, and give it a name of your own here:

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

In PHP, get the file with `php artisan vendor:publish --tag=payamak-config`.

### Sending a template

Send it by the name that you gave it:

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

With one provider and no failover you can skip the settings, and send the template's own name: `template('login-code', ...)` at Kavenegar.

### Id, params, and text

- **`id`** is the template's name, number, or code at the provider.
- **`params`** lists the values that the provider gets, in order. `CODE=code` means that the provider calls it `CODE` and you call it `code`. Without `params`, every variable goes under its own name.
- **`text`** sends normal text from your line, with the variables in braces. It is for a provider without templates: NikSMS, Magfa, or Raygan SMS.

Kavenegar, Melipayamak, Farapayamak, Payam Resan, Amoot, MsgWay, and Najva go by the order, so a template with two or more variables needs `params` for them. MsgWay has its own field for a login code: a value with the name `code` goes there, and the rest go by their order.

### What a value can have

Each provider refuses some values:

| Provider | Its rule for a template's value |
| --- | --- |
| Kavenegar | 100 characters. No spaces in `token`, `token2`, and `token3`, five in `token10`, and eight in `token20`. No line breaks or underscores |
| sms.ir | 25 characters |
| Melipayamak, Farapayamak | No links, IP addresses, or email addresses. No `;`, because it separates the values |
| FarazSMS | The type and length that you chose for the variable in the panel |
| Najva | No spaces in `token`, `token2`, and `token3`, and 100 bytes, which is 50 Persian letters. Four spaces in `token10` and eight in `token20` |
| Amoot | No `,`, because it separates the values |
| MsgWay | Ten values of 40 characters, without links. The login code has 4 to 12 digits |
| Payam Resan, Ghasedak, IPPanel, Asanak, Mediana | The documentation that we read has no rule |

A refused value is never lost silently. The error has the reason, and with failover on, the next provider gets the message.

### Names with spaces

This is about Kavenegar and Najva. For a value with spaces, such as a name, write `%token10` in the template and `token10=name` in `params`. The template still needs `%token` somewhere, because Kavenegar requires it. When a value has more spaces than its token takes, the package puts no-break spaces (U+00A0) in their place, which look the same on a phone, and a line break becomes a space. If Kavenegar refuses them, you get the error that says to use `%token10`.

## Templates in your database

With templates in a table, an admin can change them without a new release. The package asks your function for each template, by the name that you gave it. When your function finds nothing, the template comes from the settings, so you can keep both. No table is required, and the package doesn't make one: how you store templates is up to you.

### Making the table

For example, make a migration for a table with the name `sms_templates`:

| Column | Type | Example |
| --- | --- | --- |
| `name` | String | `order`, the name that your code sends |
| `provider` | String | `kavenegar` |
| `template_id` | String, empty by default | `order-sent` |
| `params` | String, empty by default | `token=number,token10=name` |
| `text` | String, empty by default | `Order {number} was sent.` It is for a provider without templates |

Make `name` and `provider` unique together. Each row is one provider's version of a template.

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

The cache is there because the function runs for every message with a template. When an admin saves a template, remove its key, and the change works at once: `cache.Forget(ctx, "sms-template:"+name)` in Go, `cache::forget(&format!("sms-template:{name}")).await?` in Rust, or `Cache::forget("sms-template:$name")` in PHP.

### When something is wrong

- **A mistake in a row**, such as letters in the number of an sms.ir template, is an error when you send, not when the application starts. So let the admin send a test message after a change.
- **When the database is down**, you get its error, and nothing is sent. The package doesn't use the settings in secret.
- With the `fake` provider, the function isn't asked, so the log shows the template's name and variables without it.
- The table has only the template's number and its values. The text itself must still be made and approved in the provider's panel, except for `text`.

## Accounts in your database

With the accounts in a table, an admin can change the provider, a key, or the order of failover in a panel, without a new release. Give the package a function that reads them. It asks your function once for each message and each question, and it never keeps the answer. So a change works in the next message, also under Octane and in a queue worker that is already running. When your function finds nothing, the settings are used.

### Making the table

The package doesn't make this table, and how you store the accounts is up to you. For example, make a migration for a table with the name `sms_accounts`:

| Column | Type | Example |
| --- | --- | --- |
| `position` | Whole number | `1`. The first account that is on sends the messages, and the next ones are its failover, in order |
| `provider` | String, unique | `kavenegar`, a name from the [providers](#providers), or [your own](#your-own-provider) |
| `username` | String, empty by default | For the providers that need one |
| `key` | Text | The API key or the password, encrypted |
| `sender` | String, empty by default | `2000500666` |
| `low_credit` | Whole number, 0 by default | `500000`, for an [alert](#an-alert-when-the-credit-is-low). 0 means no alert |
| `disabled` | Boolean, false by default | Turns the account off |

Keep the keys encrypted, as below, so that a copy of the database can't send messages from your account.

### Reading the accounts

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

### What the accounts change

- They take the place of `PAYAMAK_PROVIDER`, `PAYAMAK_FAILOVER`, and the variables of each provider. The other settings, such as the timeout, stay where they are.
- **An account that is off** is skipped, also when your code names it with `via`. The first account that is on then takes its place. You can still ask what became of the messages that it sent.
- **A mistake**, such as an account without a key, is an error when you send, not when the application starts. So let the admin send a test message after a change.
- **When the database is down**, you get its error, and nothing is sent. The package doesn't use the settings in secret.
- The function runs for every message. If you cache its answer, remove the key when an admin saves an account, and use a cache that every process shares.
- The hourly check of the credit is always in the schedule, and it asks only the accounts that have a `low_credit`.
- `url` is there too, for a [sandbox](#using-a-sandbox).

## Voice calls

A call reads a text or a login code to the person who answers. Use it when a text message doesn't arrive, such as a "Call me with the code" button.

### Making a call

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

### What each provider reads

Nine providers make calls, and each one takes something different:

| What it reads | Providers |
| --- | --- |
| Any text | Kavenegar, Ghasedak, Melipayamak |
| Only a code, such as `4821` | FarazSMS, Payam Resan, IPPanel, Asanak, Mediana |
| Templates | Kavenegar, Ghasedak, MsgWay |

The documentation of the other seven has no calls: sms.ir, Farapayamak, NikSMS, Magfa, Amoot, Najva, and Raygan SMS. A provider that can't make the call is skipped, so with failover on, the next one gets it. When none of them can, nothing is sent, and the error says why for each one.

### A login code for every provider

A login code needs a template with a version for each provider:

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

### Rules for calls

- A call needs no sender.
- **Kavenegar** reads only digits in the values of a template for a call, and the template must be allowed for calls in its panel.
- **Ghasedak** calls the values `param1` to `param10`. One value needs no name, and more need `params`, such as `param1=number`.
- **Melipayamak** asks for vowel marks (<span dir="rtl">اعراب</span>) in the text, so that it is read correctly.
- **A code** should have four to eight digits and not start with 0, because FarazSMS and Payam Resan take only those lengths, and FarazSMS refuses a 0 first.
- The receipt means that the provider accepted the call, not that someone answered it.
- In a notification, return a call in place of a message: `payamak.Message{Text: "4821", Voice: true}` in Go, `Message::call("4821")` in Rust, or `Message::call('4821')` in PHP.

## Reports, credit, and sending later

The package can also ask a provider about your messages and your account, and leave a message with it until later. The [table of providers](#reports-credit-and-more) says which provider does what.

### Sending later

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

- Only text can wait. In a template, give the provider a `text`.
- Providers that can't keep a message are skipped, so failover goes on to the next one that can. When none of them can, nothing is sent and you get an error.
- sms.ir takes a time from one hour to 365 days from now, and Najva from one minute.
- The package can't take a message back after the provider has it. To send a template later, or to be able to change your mind, delay a [queued notification](#notifications-and-queues) in place of this. That works with every provider.

### What became of a message

A receipt means that the provider accepted the message. To know whether the phone got it, ask some time later:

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

- To ask in another request, keep the receipt's provider and ID. The [stored messages](#stored-messages) and the [events](#events) have both.
- Kavenegar answers for 48 hours after the message, and Magfa for 24 hours.
- This is for text messages and templates. The documentation doesn't say whether it works for a call.

### Credit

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

The amount is a whole number, and money is always in rials: the package turns FarazSMS's tomans into rials, and drops a fraction of a rial. Melipayamak and Farapayamak count messages, so their unit is `messages`. The unit is empty when the provider's documentation doesn't say what it is.

To ask every provider that has a key in the settings:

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

The command `payamak:credit` shows the same in the terminal:

```text
Provider    Credit        Alert at  Status
kavenegar   1500032 rial  500000    OK
smsir       120           200       Low
```

A provider that doesn't answer has an error in its place.

### An alert when the credit is low

Set the credit that is low enough, for each provider that you want to watch:

```ini
# .env
KAVENEGAR_LOW_CREDIT=500000
SMSIR_LOW_CREDIT=200
PAYAMAK_LOW_CREDIT_NUMBERS=09121234567,09351234567
```

- The number is whole, and in the unit of [the credit](#credit), which is rials for money. The [table of providers](#reports-credit-and-more) has the units.
- The package then runs `payamak:credit --alert` every hour by itself. Your application's scheduler must be running, as for any scheduled task.
- When the credit reaches the number, a warning goes to the log. `PAYAMAK_LOW_CREDIT_LOG=false` turns that off.
- The numbers in `PAYAMAK_LOW_CREDIT_NUMBERS` get a text message. An empty account can't send it, so turn on [failover](#failover) for this.
- Each alert comes once. It comes again only after the credit was above the number in between. The cache remembers this, so use a cache that every process shares, and not one in memory.
- In PHP, a `config/payamak.php` that you published before version 0.4 needs `low_credit` in its accounts. Copy it from the package's file.

For an email or any other notification, listen to `CreditLow` and send [a notification of your own](#writing-the-notification):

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

- Each call returns up to 100 messages. Run it in a scheduled task.
- **Store what you get.** Kavenegar, Najva, sms.ir, Payam Resan, and Amoot give each message only once. FarazSMS, IPPanel, and Mediana give the newest messages again each time. For Ghasedak and Magfa the documentation isn't clear.
- A message has an ID at every provider except sms.ir, FarazSMS, and Magfa. Use it to skip the ones that you already have.
- Kavenegar, Ghasedak, and Najva need the line in `SENDER`.

### When the provider doesn't answer

You get a `*payamak.RequestError` in Go, an `Error::Request` in Rust, or a `RequestFailed` in PHP, with the provider, the reason, and [the code of the failure](#the-code-of-each-failure). Nothing was sent, so it is safe to ask again. There is no failover here, because only one provider knows the answer. A question that the package can't ask a provider is an `InvalidError`, an `Error::Invalid`, or an `InvalidSettings`.

### In a test

The [fake for tests](#tests) answers these questions too. A message is `delivered` unless you say otherwise:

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

Failover is off until you list the next providers:

```ini
# .env
PAYAMAK_PROVIDER=kavenegar
PAYAMAK_FAILOVER=smsir,melipayamak
```

Each message first goes to Kavenegar. What happens next depends on the answer:

| What happened | Example | What the package does |
| --- | --- | --- |
| The provider refused the message | No credit, wrong key, too many requests | Tries the next provider |
| The provider couldn't be reached | It is down, or its name isn't found | Tries the next provider |
| The number is the problem | Wrong number, blacklist | Stops, because no provider should send it |
| The answer never came | Timeout, HTTP 500 | Asks the provider about the message where it can. Otherwise it stops, so nobody gets the message twice |

After a lost answer, Kavenegar (for text) and FarazSMS recognize a repeated message, and Payam Resan, Ghasedak, and Magfa have a request that finds it. The other providers can't tell.

A login code is different: getting it twice is better than not getting it. Turn that on for one message, as below, or for every message with `PAYAMAK_ALLOW_DUPLICATES=true`.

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

A template goes only through the providers that have a version of it, so give each failover provider one. Each provider that fails is in the log as a warning, with its reason and [its code](#the-code-of-each-failure), and without the number.

## Errors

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

A request can take 10 seconds (`PAYAMAK_TIMEOUT`), and with failover each provider has its own 10 seconds. Queue the messages that a page doesn't have to wait for.

### The code of each failure

`reason` is what the provider wrote, for a person to read. For your own text or alert, use `failure`, which every attempt has:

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

The codes come from each provider's documentation. A provider that has no code of its own for something, such as an empty account, gives `rejected`. When a message was sent only after failover, the event [`MessageSent`](#events) has the attempts before it, so you also hear about an empty account that failover hid.

## Notifications and queues

### The user's number

First, say where a user's number is:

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

Then write the notification:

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

### Sending it

And send it:

```go
err := notification.Queue(ctx, notifications.OrderSent{Number: "1405"}, user)
```

```rust
laravel::notification::to(&user).queue(OrderSent { number: "1405".into() }).await?;
```

```php
$user->notify(new OrderSent('1405'));
```

### Queues and other rules

- Send without a queue with `notification.Send` in Go, `.send()` in Rust, or without `ShouldQueue` in PHP.
- A user without a number is skipped.
- In PHP, send to a number without a user: `Notification::route('payamak', '09121234567')->notify(...)`.
- The queue tries again after a failure that is safe to repeat. After a lost answer it doesn't. PHP then reports the exception and finishes the job.

## The fake provider

`PAYAMAK_PROVIDER=fake` is the default. It sends nothing and costs nothing. Every message goes to the log. Ask for a login code in your application, and read it there.

To read the messages in a page in place of the log, publish [the table, and the page](#stored-messages) if you want ours.

See what your application does when a message fails:

```ini
# .env
PAYAMAK_FAKE_RESULT=failed        # no provider sent it
PAYAMAK_FAKE_RESULT=unconfirmed   # the answer never came
```

## Tests

### Testing that a message is sent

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

No request is made, but a wrong number or template still fails. In Go, import `github.com/spirket/laravel-payamak/payamaktest`.

### Testing your failover

The fake can also have problems, one provider at a time:

| Go | Rust | PHP | |
| --- | --- | --- | --- |
| `sms.Fail("kavenegar")` | `sms.fail_at("kavenegar")` | `$sms->fail('kavenegar')` | Kavenegar refuses messages, and failover goes on |
| `sms.FailWith(payamak.FailureNoCredit, "kavenegar")` | `sms.fail_at_with("kavenegar", Failure::NoCredit)` | `$sms->failWith(Failure::NoCredit, 'kavenegar')` | The same, with [the code of a failure](#the-code-of-each-failure) |
| `sms.Refuse("kavenegar")` | `sms.refuse_at("kavenegar")` | `$sms->refuse('kavenegar')` | Kavenegar says that the number is the problem |
| `sms.LoseAnswer("kavenegar")` | `sms.lose_answer_at("kavenegar")` | `$sms->loseAnswer('kavenegar')` | Kavenegar's answer never comes |
| `sms.Fail()` | `sms.fail()` | `$sms->fail()` | Every provider fails. The others work this way too |
| `sms.Work()` | `sms.work()` | `$sms->work()` | Every provider works again |

### Looking at the messages

| Go | Rust | PHP | |
| --- | --- | --- | --- |
| `sms.Sent()` | `sms.sent()` | `$sms->sent()` | The messages, with the provider of each |
| `sms.AssertNothingSent()` | `sms.assert_nothing_sent()` | `$sms->assertNothingSent()` | Fails the test if a message was sent |

## Your own provider

### Writing the provider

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

### Using it

Then `PAYAMAK_PROVIDER=mypanel`, failover, templates, and tests work with it. For a template, `text` is empty and the delivery has the template and its params. When the number is the problem, answer `payamak.Refused(...)`, `ProviderError::Refused(...)`, or `Result::refused(...)`, and failover stops. When it isn't sent for a reason that has [a code](#the-code-of-each-failure), give the code: `payamak.Rejected(reason, payamak.FailureNoCredit)`, `ProviderError::Rejected(Failure::NoCredit, reason)`, or `Result::rejected($reason, Failure::NoCredit)`.

### Adding voice calls

For [voice calls](#voice-calls), add a `Call` method in Go (`payamak.Caller`), `const CALLS: bool = true` in Rust and look at `delivery.voice` in `send`, or implement `Negahi\Payamak\Contracts\Caller` in PHP. Without it, a call skips your provider.

## Events

`MessageSent` has the number, the message, the receipt, and the attempts that failed before it. `MessageFailed` has the number, the message, and the error. `CreditLow` is about [an account that runs low](#an-alert-when-the-credit-is-low). A listener that fails is reported, and doesn't fail the message.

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

## Stored messages

The package can keep every message in a table, for a report or for a page that shows the messages during development. All of it is off, and none of it comes by itself: your application's database is made only by your application's own migrations.

### What you can publish

| | PHP | Go and Rust |
| --- | --- | --- |
| **Migrations** | `php artisan vendor:publish --tag=payamak-migrations` | `laravel payamak:publish migrations` |
| **Page** | `php artisan vendor:publish --tag=payamak-views` | `laravel payamak:publish views` |
| **Settings** | `php artisan vendor:publish --tag=payamak-config` | In code |

Publishing copies the files into your application, and from then on they are yours. A file that is already there stays as it is.

### Keeping the messages

1. Publish the migrations, and run `migrate`.
2. Set `PAYAMAK_STORE=true`.

| Column | |
| --- | --- |
| `to` | The number |
| `text`, `template`, `vars` | What was sent |
| `voice` | Whether it was a voice call |
| `status` | `sent`, `failed`, or `unconfirmed` |
| `provider`, `provider_id` | Who sent it, and its number there |
| `error` | Why it failed |
| `created_at` | When, in UTC |

The table then has your users' numbers and login codes, so delete old rows on a schedule. `sent` means that the provider accepted the message, not that the phone got it.

### The messages in JSON

The package has a handler that answers with the newest 50 stored messages. It adds no route for it, so choose the address yourself:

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

It answers like this:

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

**The messages can have login codes**, so add this route only in local development, as above, or behind a login that only your team has.

### The page

If you don't want to make a page of your own, publish ours, and give it an address in the same place. It reads the messages from `/payamak`, which is a constant in the file, and updates by itself:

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

## Settings

| Variable | Unless set | |
| --- | --- | --- |
| `PAYAMAK_PROVIDER` | `fake` | The first provider |
| `PAYAMAK_FAILOVER` | Empty | The next providers, with commas. Failover is off when it is empty |
| `PAYAMAK_ALLOW_DUPLICATES` | `false` | Go on after a lost answer, even if the message can arrive twice |
| `PAYAMAK_TIMEOUT` | `10` | The most seconds for one request |
| `PAYAMAK_FAKE_RESULT` | `sent` | What the fake provider answers: `sent`, `failed`, or `unconfirmed` |
| `PAYAMAK_LOW_CREDIT_LOG` | `true` | Write a warning to the log when the [credit is low](#an-alert-when-the-credit-is-low) |
| `PAYAMAK_LOW_CREDIT_NUMBERS` | Empty | The numbers that get a text message about it, with commas |
| `PAYAMAK_STORE` | `false` | Keep the messages in [the table that you published](#stored-messages) |

Each provider's variables are in [Providers](#providers), and each can also have `<PROVIDER>_LOW_CREDIT`, such as `KAVENEGAR_LOW_CREDIT`. In code, the settings are in `payamak.New(func(cfg *payamak.Config) { ... })` in Go, the `PayamakConfig` section in Rust, and `config/payamak.php` in PHP.

The package reads the settings again for each message, and [accounts from your database](#accounts-in-your-database) come before the ones here.

## Before you go live

1. Set the real provider, and send one message to your own phone, as text and with each template.
2. Do the same with each failover provider, with `Via`, `via`, or `->via()`, and with a voice call if you use them.
3. If a provider answers something that this package doesn't know, [open an issue](https://github.com/spirket/laravel-payamak/issues) with the answer, without your key.

An answer that the package can't read counts as unconfirmed, not as sent.

### Limit who can ask for a code

Anyone can use a page that sends login codes to empty your account, by asking for codes for many numbers. The package sees only the number, so put the limit in your application, which also knows who is asking. Laravel has what you need:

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

- The first limit is for the person who asks, and the second one keeps a number from getting too many messages. Change 30 and 5 to what fits your application. Many people can share one IP address on a mobile network, so don't make the first one too small.
- Check that the number is written as `09121234567` before this. Otherwise, each way of writing it has its own count.
- Behind a load balancer or a CDN, set your trusted proxies in Laravel. Without them, everyone has the same IP address.
- [An alert when the credit is low](#an-alert-when-the-credit-is-low) tells you when something gets past these.

## Good to know

- Melipayamak, Farapayamak, NikSMS, Asanak, and Payam Resan get the key in the request's body, Kavenegar gets it in the address, and Najva gets the key and the message in the address, because their APIs work that way. The package leaves them out of its errors and logs.

## License

A [Spirket](https://spirket.github.io) package, made by [Morteza Negahi](https://github.com/m-negahi). [MIT](LICENSE).
