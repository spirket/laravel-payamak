# پترن پیامک و کد ورود در لاراول

پترن را یک بار با نام دلخواه خود تعریف و از طریق هر سرویسی ارسال کنید.

پترن متنی است که سرویس از قبل تایید کرده است و آن را از خط خودش ارسال می‌کند. به همین دلیل سریع‌تر از متن عادی می‌رسد و به شماره‌هایی هم که پیامک تبلیغاتی را مسدود کرده‌اند ارسال می‌شود. برای کد ورود و وضعیت سفارش از پترن استفاده کنید.

## تعریف پترن

پترن را در پنل سرویس بسازید. سپس در تنظیمات، یک نام دلخواه به آن بدهید و شناسه‌ی آن در سرویس را بنویسید:


```go
// bootstrap/app.go
// داخل Options:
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


در PHP ابتدا فایل تنظیمات را منتشر کنید:


```sh
php artisan vendor:publish --tag=payamak-config
```


## ارسال پترن

پترن را با همان نام و مقدار هر متغیر ارسال کنید:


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


اگر فقط یک سرویس دارید و جایگزین خودکار خاموش است، تعریف پترن در تنظیمات لازم نیست. می‌توانید نام پترن در خود سرویس را بنویسید، مثلاً `template('login-code', ...)` در کاوه‌نگار.

## گزینه‌های پترن

- **`id`** نام، شماره یا کد پترن در پنل سرویس است.
- **`params`** فهرست مقدارهایی است که سرویس به ترتیب دریافت می‌کند. `CODE=code` یعنی نام متغیر در سرویس `CODE` است و شما آن را `code` می‌نامید. بدون `params`، هر متغیر با نام خودش فرستاده می‌شود.
- **`text`** به‌جای پترن، یک متن عادی را از خط خودتان ارسال می‌کند و متغیرها داخل آکولاد نوشته می‌شوند. از آن برای سرویس‌هایی استفاده کنید که پترن ندارند: نیک اس‌ام‌اس، مگفا و رایگان اس‌ام‌اس.

کاوه‌نگار، ملی‌پیامک، فراپیامک، پیام‌رسان، آموت، راه پیام و نجوا مقدارها را بر اساس ترتیب می‌خوانند. برای این سرویس‌ها، پترنی که دو متغیر یا بیشتر دارد باید `params` داشته باشد. راه پیام برای کد ورود یک فیلد جداگانه دارد: مقداری که نامش `code` است در آن قرار می‌گیرد و بقیه به ترتیب فرستاده می‌شوند.

## محدودیت مقدارهای پترن

هر سرویس بعضی از مقدارها را رد می‌کند:

| سرویس | محدودیت‌ها |
| --- | --- |
| `kavenegar` | تا ۱۰۰ کاراکتر. در `token` و `token2` و `token3` بدون فاصله، در `token10` تا پنج فاصله و در `token20` تا هشت فاصله. بدون خط جدید و `_` |
| `smsir` | تا ۲۵ کاراکتر |
| `melipayamak`، `farapayamak` | بدون لینک، IP و ایمیل. بدون `;` چون مقدارها با آن جدا می‌شوند |
| `farazsms` | نوع و طولی که در پنل برای متغیر انتخاب کرده‌اید |
| `najva` | در `token` و `token2` و `token3` بدون فاصله و تا ۱۰۰ بایت، یعنی ۵۰ حرف فارسی. در `token10` تا چهار فاصله و در `token20` تا هشت فاصله |
| `amoot` | بدون `,` چون مقدارها با آن جدا می‌شوند |
| `msgway` | تا ده مقدار، هر کدام تا ۴۰ کاراکتر و بدون لینک. کد ورود ۴ تا ۱۲ رقم است |
| `payamresan`، `ghasedak`، `ippanel`، `asanak`، `mediana` | در مستندات محدودیتی نیامده است |

وقتی سرویسی یک مقدار را رد کند، دلیل آن در خطا می‌آید. اگر جایگزین خودکار روشن باشد، پیام به سرویس بعدی می‌رود.

## مقدارهای دارای فاصله

کاوه‌نگار و نجوا فقط در بعضی از توکن‌ها فاصله را می‌پذیرند. برای مقداری مانند نام افراد، در متن پترن `%token10` و در `params` عبارت `token10=name` را بنویسید. کاوه‌نگار وجود `%token` را هم در پترن اجباری کرده است.

اگر تعداد فاصله‌ها از حد مجاز توکن بیشتر باشد، پکیج به‌جای آن‌ها فاصله‌ی نشکن (U+00A0) می‌گذارد که روی گوشی همان شکل را دارد. خط جدید هم به فاصله تبدیل می‌شود. اگر کاوه‌نگار مقدار را نپذیرد، متن خطا استفاده از `%token10` را پیشنهاد می‌کند.

