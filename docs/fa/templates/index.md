# پترن پیامک و کد ورود در لاراول

یک اسم دلخواه برای پترن در همه‌ی سرویس‌ها، برای کد ورود و سفارش.

سرویس‌ها پترن را از خط خودشان می‌فرستند. سریع‌تر از متن عادی می‌رسد و به شماره‌هایی که پیامک تبلیغاتی را بسته‌اند هم می‌رسد.

## اسم گذاشتن روی پترن

پترن را در پنل سرویس بسازید و اینجا اسم دلخواه خودتان را به آن بدهید:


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


در PHP این فایل را با `php artisan vendor:publish --tag=payamak-config` بگیرید.

## فرستادن پترن

آن را با اسمی که رویش گذاشته‌اید بفرستید:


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


اگر یک سرویس دارید و جایگزین خودکار خاموش است، تنظیم لازم نیست و می‌توانید اسم خود پترن را بفرستید، مثلاً `template('login-code', ...)` در کاوه‌نگار.

## معنی id و params و text

- **`id`** اسم، شماره یا کد پترن در پنل سرویس است.
- **`params`** مقدارهایی است که سرویس می‌گیرد، به ترتیب. `CODE=code` یعنی اسمش در سرویس `CODE` است و شما به آن `code` می‌گویید. بدون `params` هر متغیر با اسم خودش فرستاده می‌شود.
- **`text`** به‌جای پترن، متن عادی را از خط خودتان می‌فرستد و متغیرها داخل آکولاد می‌آیند. برای سرویسی است که پترن ندارد: نیک اس‌ام‌اس، مگفا و رایگان اس‌ام‌اس.

کاوه‌نگار، ملی‌پیامک، فراپیامک، پیام‌رسان، آموت، راه پیام و نجوا مقدارها را به ترتیب می‌گیرند. پس پترنی که دو متغیر یا بیشتر دارد برای آن‌ها `params` می‌خواهد. راه پیام برای کد ورود جای جدایی دارد: مقداری که اسمش `code` است آنجا می‌رود و بقیه به ترتیب فرستاده می‌شوند.

## هر مقدار چه چیزی می‌تواند داشته باشد

هر سرویس بعضی مقدارها را رد می‌کند:

| سرویس | قانون آن برای مقدار پترن |
| --- | --- |
| کاوه‌نگار | تا ۱۰۰ کاراکتر. در `token` و `token2` و `token3` بدون فاصله، در `token10` تا پنج فاصله و در `token20` تا هشت فاصله. بدون خط جدید و `_` |
| sms.ir | تا ۲۵ کاراکتر |
| ملی‌پیامک و فراپیامک | بدون لینک، IP و ایمیل. بدون `;` چون مقدارها با آن جدا می‌شوند |
| فراز اس‌ام‌اس | نوع و طولی که در پنل برای متغیر انتخاب کرده‌اید |
| نجوا | در `token` و `token2` و `token3` بدون فاصله و تا ۱۰۰ بایت، یعنی ۵۰ حرف فارسی. در `token10` تا چهار فاصله و در `token20` تا هشت فاصله |
| آموت | بدون `,` چون مقدارها با آن جدا می‌شوند |
| راه پیام | تا ده مقدار، هر کدام تا ۴۰ کاراکتر و بدون لینک. کد ورود ۴ تا ۱۲ رقم است |
| پیام‌رسان، قاصدک، آی‌پی‌پنل، آسانک و مدیانا | در مستنداتی که خواندیم قانونی نیامده است |

مقداری که رد شود بی‌صدا گم نمی‌شود. دلیل آن در خطا می‌آید و اگر جایگزین خودکار روشن باشد، پیام به سرویس بعدی می‌رود.

## اسم‌هایی که فاصله دارند

این بخش برای کاوه‌نگار و نجواست. برای مقداری که فاصله دارد، مثل اسم آدم‌ها، در متن پترن `%token10` و در `params` عبارت `token10=name` را بنویسید. خود `%token` هم باید جایی در پترن باشد، چون کاوه‌نگار آن را اجباری کرده است. اگر مقداری بیشتر از حد مجاز فاصله داشته باشد، پکیج به‌جای فاصله‌ها فاصله‌ی نشکن (U+00A0) می‌گذارد که روی گوشی همان شکل را دارد. خط جدید هم به فاصله تبدیل می‌شود. مستنداتشان نمی‌گوید که فاصله‌ی نشکن را قبول می‌کنند، پس قبل از اینکه رویش حساب کنید [امتحانش کنید](../live/index.md). اگر کاوه‌نگار قبول نکند، خطایی می‌گیرید که می‌گوید از `%token10` استفاده کنید.

