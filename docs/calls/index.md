# Voice calls with a login code

A call reads a text or a login code to the person, through the nine providers that have it.

A call reads a text or a login code to the person who answers. Use it when a text message doesn't arrive, such as a "Call me with the code" button.

## Making a call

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

## What each provider reads

Nine providers make calls, and each one takes something different:

| What it reads | Providers |
| --- | --- |
| Any text | Kavenegar, Ghasedak, Melipayamak |
| Only a code, such as `4821` | FarazSMS, Payam Resan, IPPanel, Asanak, Mediana |
| Templates | Kavenegar, Ghasedak, MsgWay |

The documentation of the other seven has no calls: sms.ir, Farapayamak, NikSMS, Magfa, Amoot, Najva, and Raygan SMS. A provider that can't make the call is skipped, so with failover on, the next one gets it. When none of them can, nothing is sent, and the error says why for each one.

## A login code for every provider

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

## Rules for calls

- A call needs no sender.
- **Kavenegar** reads only digits in the values of a template for a call, and the template must be allowed for calls in its panel.
- **Ghasedak** calls the values `param1` to `param10`. One value needs no name, and more need `params`, such as `param1=number`.
- **Melipayamak** asks for vowel marks (<span dir="rtl">اعراب</span>) in the text, so that it is read correctly.
- **A code** should have four to eight digits and not start with 0, because FarazSMS and Payam Resan take only those lengths, and FarazSMS refuses a 0 first.
- The receipt means that the provider accepted the call, not that someone answered it.
- In a notification, return a call in place of a message: `payamak.Message{Text: "4821", Voice: true}` in Go, `Message::call("4821")` in Rust, or `Message::call('4821')` in PHP.

