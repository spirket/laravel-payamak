# تماس صوتی برای کد ورود

یک متن یا کد ورود را با تماس تلفنی برای مخاطب بخوانید، از طریق نُه سرویس.

تماس صوتی یک متن یا کد ورود را برای کسی که پاسخ می‌دهد می‌خواند. وقتی پیامک نمی‌رسد از آن استفاده کنید، برای نمونه پشت دکمه‌ی «دریافت کد با تماس».

## برقراری تماس

برای خواندن متن از `Call` و برای خواندن پترن از `CallTemplate` استفاده کنید:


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


رسید یعنی سرویس تماس را پذیرفته است، نه اینکه کسی به آن پاسخ داده باشد. تماس صوتی به خط فرستنده نیاز ندارد.

## محتوای قابل خواندن در هر سرویس

نُه سرویس تماس صوتی دارند و هر کدام محتوای متفاوتی را می‌پذیرند:

| محتوا | سرویس‌ها |
| --- | --- |
| هر متنی | `kavenegar`، `ghasedak`، `melipayamak` |
| فقط کد، مثل `4821` | `farazsms`، `payamresan`، `ippanel`، `asanak`، `mediana` |
| پترن | `kavenegar`، `ghasedak`، `msgway` |

در مستندات هفت سرویس دیگر تماس صوتی وجود ندارد: sms.ir، فراپیامک، نیک اس‌ام‌اس، مگفا، آموت، نجوا و رایگان اس‌ام‌اس. اگر جایگزین خودکار روشن باشد، پکیج از سرویسی که نمی‌تواند تماس بگیرد عبور می‌کند. اگر هیچ سرویسی نتواند، چیزی ارسال نمی‌شود و دلیل هر سرویس در خطا می‌آید.

## کد ورود با تماس صوتی

برای خواندن کد ورود با هر یک از این سرویس‌ها، پترنی تعریف کنید که برای هر سرویس یک نسخه داشته باشد:


```go
// bootstrap/app.go
// داخل Options:
Packages: []laravel.Package{
	payamak.New(func(cfg *payamak.Config) {
		cfg.Templates = map[string]map[string]payamak.Template{
			"login-call": {
				payamak.Kavenegar:   {ID: "login-call"}, // پترنی که پنل آن را برای تماس مجاز کرده است
				payamak.FarazSMS:    {Text: "{code}"},   // این سرویس فقط کد را می‌خواند
				payamak.Melipayamak: {Text: "کُدِ وُرودِ شُما {code} اَست."},
			},
		}
	}),
},
```

```rust
// src/app.rs
// داخل with_config:
config.section_mut::<PayamakConfig>().templates = [(
    "login-call".to_owned(),
    [
        // پترنی که پنل آن را برای تماس مجاز کرده است.
        ("kavenegar".to_owned(), Template::id("login-call")),
        // این سرویس فقط کد را می‌خواند.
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
        'kavenegar' => ['id' => 'login-call'],   // پترنی که پنل آن را برای تماس مجاز کرده است
        'farazsms' => ['text' => '{code}'],      // این سرویس فقط کد را می‌خواند
        'melipayamak' => ['text' => 'کُدِ وُرودِ شُما {code} اَست.'],
    ],
],
```


## قوانین هر سرویس

- **کاوه‌نگار** در پترن تماس فقط مقدارهای عددی را می‌خواند. پترن باید در پنل آن برای تماس مجاز شده باشد.
- **قاصدک** مقدارها را `param1` تا `param10` می‌نامد. یک مقدار نیازی به نام ندارد. برای بیشتر از یک مقدار، `params` را تنظیم کنید، مانند `param1=number`.
- **ملی‌پیامک** برای خواندن درست، به متن اعراب‌دار نیاز دارد.
- **فراز اس‌ام‌اس و پیام‌رسان** کدهای چهار تا هشت رقمی را می‌پذیرند و فراز اس‌ام‌اس کدی را که با صفر شروع شود رد می‌کند. کدها را مطابق هر دو قانون بسازید.

برای برقراری تماس از داخل [نوتیفیکیشن](../notifications/index.md)، به‌جای متن یک تماس برگردانید:


```go
payamak.Message{Text: "4821", Voice: true}
```

```rust
Message::call("4821")
```

```php
Message::call('4821');
```


