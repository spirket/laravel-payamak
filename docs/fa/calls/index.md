# تماس صوتی برای کد ورود

تماس صوتی یک متن یا کد ورود را برای مخاطب می‌خواند، با نُه سرویسی که آن را دارند.

تماس صوتی یک متن یا کد ورود را برای کسی که گوشی را برمی‌دارد می‌خواند. وقتی پیامک نمی‌رسد به کار می‌آید، مثلاً برای دکمه‌ی «کد را با تماس بگو».

## گرفتن تماس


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


## هر سرویس چه می‌خواند

نُه سرویس تماس صوتی دارند و هر کدام چیز متفاوتی می‌خواند:

| چه می‌خواند | سرویس‌ها |
| --- | --- |
| هر متنی | کاوه‌نگار، قاصدک، ملی‌پیامک |
| فقط کد، مثل `4821` | فراز اس‌ام‌اس، پیام‌رسان، آی‌پی‌پنل، آسانک، مدیانا |
| پترن | کاوه‌نگار، قاصدک، راه پیام |

در مستندات هفت سرویس دیگر تماس صوتی نیست: sms.ir، فراپیامک، نیک اس‌ام‌اس، مگفا، آموت، نجوا و رایگان اس‌ام‌اس. سرویسی که نتواند تماس بگیرد رد می‌شود و اگر جایگزین خودکار روشن باشد نوبت سرویس بعدی است. اگر هیچ‌کدام نتوانند، چیزی ارسال نمی‌شود و خطا دلیل هر کدام را می‌گوید.

## کد ورود برای همه‌ی سرویس‌ها

کد ورود پترنی می‌خواهد که برای هر سرویس یک نسخه داشته باشد:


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


## قانون‌های تماس

- تماس صوتی فرستنده (`SENDER`) نمی‌خواهد.
- **کاوه‌نگار** در پترنِ تماس فقط مقدار عددی را می‌خواند و پترن باید در پنل آن برای تماس مجاز باشد.
- **قاصدک** اسم مقدارها را `param1` تا `param10` گذاشته است. یک مقدار اسم نمی‌خواهد و برای بیشتر از یکی `params` را بنویسید، مثل `param1=number`.
- **ملی‌پیامک** می‌خواهد متن اعراب داشته باشد تا درست خوانده شود.
- **کد** بهتر است چهار تا هشت رقم باشد و با صفر شروع نشود، چون فراز اس‌ام‌اس و پیام‌رسان فقط همین طول را قبول می‌کنند و فراز اس‌ام‌اس صفرِ اول را رد می‌کند.
- رسید یعنی سرویس تماس را قبول کرده، نه اینکه کسی جواب داده است.
- در نوتیفیکیشن به‌جای پیام یک تماس برگردانید: در Go `payamak.Message{Text: "4821", Voice: true}`، در Rust `Message::call("4821")` و در PHP `Message::call('4821')`.

