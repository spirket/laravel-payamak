# SMS templates and login codes in Laravel

One name of your own for a template at every provider, for login codes and orders.

Providers send templates (<span dir="rtl">پترن</span>) from their own lines, faster than normal text and to numbers that blocked advertising.

## Naming your templates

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

## Sending a template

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

## Id, params, and text

- **`id`** is the template's name, number, or code at the provider.
- **`params`** lists the values that the provider gets, in order. `CODE=code` means that the provider calls it `CODE` and you call it `code`. Without `params`, every variable goes under its own name.
- **`text`** sends normal text from your line, with the variables in braces. It is for a provider without templates: NikSMS, Magfa, or Raygan SMS.

Kavenegar, Melipayamak, Farapayamak, Payam Resan, Amoot, MsgWay, and Najva go by the order, so a template with two or more variables needs `params` for them. MsgWay has its own field for a login code: a value with the name `code` goes there, and the rest go by their order.

## What a value can have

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

## Names with spaces

This is about Kavenegar and Najva. For a value with spaces, such as a name, write `%token10` in the template and `token10=name` in `params`. The template still needs `%token` somewhere, because Kavenegar requires it. When a value has more spaces than its token takes, the package puts no-break spaces (U+00A0) in their place, which look the same on a phone, and a line break becomes a space. Their documentation doesn't say that they take no-break spaces, so [try it](../live/index.md) before you depend on it. If Kavenegar refuses them, you get the error that says to use `%token10`.

