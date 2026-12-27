# Voice calls with a login code

Read a text or a login code to a person in a phone call, through nine providers.

A voice call reads a text or a login code to the person who answers. Use it when a text message doesn't arrive, for example behind a "Call me with the code" button.

## Making a call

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

## What each provider reads

Nine providers make calls, and each one accepts different content:

| Content | Providers |
| --- | --- |
| Any text | `kavenegar`, `ghasedak`, `melipayamak` |
| Only a code, such as `4821` | `farazsms`, `payamresan`, `ippanel`, `asanak`, `mediana` |
| Templates | `kavenegar`, `ghasedak`, `msgway` |

The documentation of the other seven has no voice calls: sms.ir, Farapayamak, NikSMS, Magfa, Amoot, Najva, and Raygan SMS. With failover on, a provider that can't make the call is skipped. If none of them can, nothing is sent, and the error has the reason for each provider.

## Login codes by voice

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

## Rules of each provider

- **Kavenegar** reads only digits in the values of a call's template, and you must allow the template for calls in its panel.
- **Ghasedak** names the values `param1` to `param10`. One value needs no name. For more, set `params`, such as `param1=number`.
- **Melipayamak** needs vowel marks (<span dir="rtl">اعراب</span>) in the text to read it correctly.
- **FarazSMS and Payam Resan** accept codes of four to eight digits, and FarazSMS refuses a code that starts with 0. Generate codes that follow both rules.

To make a call from a [notification](../notifications/index.md), return a call in place of a text:

```go
payamak.Message{Text: "4821", Voice: true}
```

```rust
Message::call("4821")
```

```php
Message::call('4821');
```

