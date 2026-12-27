# SMS templates and login codes in Laravel

Define a template once under your own name, and send it through any provider.

A template (<span dir="rtl">پترن</span>) is a text that the provider approves in advance. The provider sends it from its own line, so it arrives faster than normal text, and it reaches numbers that have blocked advertising. Use templates for login codes and order updates.

## Defining templates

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

## Sending a template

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

## Template options

- **`id`** is the template's name, number, or code at the provider.
- **`params`** lists the values that the provider gets, in order. `CODE=code` means that the provider calls the variable `CODE` and you call it `code`. Without `params`, each variable is sent under its own name.
- **`text`** sends normal text from your own line, with the variables in braces. Use it for the providers that have no templates: NikSMS, Magfa, and Raygan SMS.

Kavenegar, Melipayamak, Farapayamak, Payam Resan, Amoot, MsgWay, and Najva read the values by their order. For these providers, a template with two or more variables must have `params`. MsgWay has a separate field for a login code: the value named `code` goes there, and the others go in order.

## Limits of template values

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

## Values with spaces

Kavenegar and Najva accept spaces only in some tokens. For a value such as a person's name, write `%token10` in the template and `token10=name` in `params`. Kavenegar also requires `%token` somewhere in the template.

When a value has more spaces than its token accepts, the package replaces them with no-break spaces (U+00A0), which look the same on a phone. A line break becomes a space. If Kavenegar refuses the value, the error tells you to use `%token10`.

