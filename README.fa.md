<div dir="rtl">

# پیامک برای لاراول در PHP، Go و Rust

با این پکیج از [Laravel Go](https://github.com/laravel/go-framework)، [Laravel Rust](https://github.com/laravel/rust-framework) و [Laravel برای PHP](https://github.com/laravel/framework) نسخه‌های ۱۰ تا ۱۳ پیامک می‌فرستید، از طریق کاوه‌نگار، sms.ir، ملی‌پیامک، فراپیامک، فراز اس‌ام‌اس، پیام‌رسان، نیک اس‌ام‌اس، قاصدک، مگفا، آی‌پی‌پنل، آسانک، آموت، راه پیام، نجوا، مدیانا و رایگان اس‌ام‌اس. [English](README.md)

- **یک روش ارسال برای ۱۶ سرویس:** سرویس را در `.env` عوض می‌کنید، نه در کد.
- **جایگزین خودکار (failover) که خودتان روشن می‌کنید:** اگر سرویسی پیام را رد کند یا قطع باشد، سرویس بعدی آن را می‌فرستد. پیامی که شاید ارسال شده باشد دوباره فرستاده نمی‌شود.
- **سرویس fake برای زمان توسعه**، و صفحه‌ای که منتشرش می‌کنید تا کد ورود را بدون گوشی ببینید.
- **هیچ چیز خودکار نیست:** پکیج در برنامه‌ی شما جدول، مسیر یا صفحه‌ای نمی‌سازد. هر چه بخواهید خودتان منتشر می‌کنید.
- **حساب‌ها از پایگاه داده‌ی خودتان**، پس مدیر سرویس یا کلید را عوض می‌کند و همان لحظه کار می‌کند.
- **یک کد برای هر خطا**، مثل `no_credit`، برای متن و هشدار خودتان.
- **پترن** با یک اسم برای همه‌ی سرویس‌ها، از تنظیمات یا از پایگاه داده‌ی خودتان.
- **تماس صوتی** که کد ورود را می‌خواند، با نُه سرویس.
- **گزارش تحویل، اعتبار، پیامک دریافتی و ارسال زمان‌دار**، هر جا که مستندات سرویس اجازه بدهد.
- **هشدار کم شدن اعتبار** در لاگ، با پیامک یا با نوتیفیکیشن خودتان.
- **یک متن به چند شماره**، با نتیجه‌ی جدا برای هر شماره.
- **نوتیفیکیشن، صف، رویداد و fake برای تست**، که می‌توانید خطاها را هم در آن روشن کنید.
- **سرویس دلخواه خودتان** هم با همه‌ی این‌ها کار می‌کند.
- **رفتار یکسان در هر سه زبان:** هر سه با درخواست‌ها و پاسخ‌های یکسان تست می‌شوند.

## فهرست

[نصب](#install-fa) · [ارسال پیام](#send-fa) · [سرویس‌ها](#providers-fa) · [امکانات هر سرویس](#features-fa) · [پترن و کد ورود](#templates-fa) · [پترن در پایگاه داده](#database-fa) · [حساب‌ها در پایگاه داده](#accounts-fa) · [تماس صوتی](#calls-fa) · [گزارش، اعتبار و ارسال زمان‌دار](#reports-fa) · [جایگزین خودکار](#failover-fa) · [خطاها](#errors-fa) · [نوتیفیکیشن و صف](#notifications-fa) · [سرویس fake](#fake-fa) · [تست](#tests-fa) · [سرویس دلخواه](#own-fa) · [رویدادها](#events-fa) · [ذخیره‌ی پیام‌ها](#stored-fa) · [تنظیمات](#settings-fa) · [قبل از استفاده‌ی واقعی](#before-live) · [خوب است بدانید](#notes-fa)

<a name="install-fa"></a>

## نصب

</div>

| | |
| --- | --- |
| **Go** | `go get github.com/spirket/laravel-payamak` |
| **Rust** | `cargo add laravel-payamak` |
| **PHP** | `composer require spirket/laravel-payamak` |

<div dir="rtl">

لاراول PHP خودش پکیج را پیدا می‌کند و کار دیگری لازم نیست. در Go و Rust آن را به برنامه اضافه کنید:

</div>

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

<div dir="rtl">

پکیج جدولی نمی‌سازد و مسیر یا صفحه‌ای هم اضافه نمی‌کند. اگر می‌خواهید پیام‌ها را در یک صفحه ببینید یا برای گزارش نگه دارید، [هر چه لازم دارید منتشر کنید](#stored-fa).

بدون هیچ تنظیمی، سرویس `fake` است و چیزی واقعاً ارسال نمی‌شود. برای پیام واقعی، سرویس را در `.env` مشخص کنید، یا [حساب‌ها را در پایگاه داده نگه دارید](#accounts-fa):

</div>

```ini
# .env
PAYAMAK_PROVIDER=kavenegar
KAVENEGAR_API_KEY=your-key
KAVENEGAR_SENDER=2000500666
```

<div dir="rtl">

<a name="send-fa"></a>

## ارسال پیام

</div>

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

<div dir="rtl">

شماره را هر طور بنویسید قبول است: `09121234567`، `+98 912 123 4567`، `00989121234567` یا `۰۹۱۲۱۲۳۴۵۶۷`. فقط شماره‌ی موبایل ایران پشتیبانی می‌شود.

<a name="many-fa"></a>

### یک متن به چند شماره

</div>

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

<div dir="rtl">

- هر شماره نتیجه‌ی خودش، ردیف خودش در [پیام‌های ذخیره‌شده](#stored-fa) و [رویداد](#events-fa) خودش را دارد. شماره‌ای که دو بار آمده باشد متن را یک بار می‌گیرد.
- هفت سرویس شماره‌ها را در یک درخواست می‌گیرند، هر بار حداکثر ۲۰۰ شماره. برای بقیه، هر شماره یک درخواست جدا دارد. اینکه کدام سرویس چطور است در [جدول امکانات](#features-fa) آمده است.
- اگر [جایگزین خودکار](#failover-fa) روشن باشد، سرویس بعدی فقط شماره‌هایی را می‌گیرد که ارسال نشده‌اند.
- برای هزاران شماره، این کار را در یک job در صف انجام دهید، چون هر درخواست زمان می‌برد. اگر job دوباره اجرا شود به همه‌ی شماره‌ها دوباره می‌فرستد، پس تلاش دوباره را برایش خاموش کنید.
- این فقط برای متن است. برای پترن، برای هر شماره یک [نوتیفیکیشن](#notifications-fa) در صف بگذارید.

<a name="providers-fa"></a>

## سرویس‌ها

### متغیرهای هر سرویس

| اسم | متغیرها | پترن |
| --- | --- | --- |
| `kavenegar` | `KAVENEGAR_API_KEY`، `KAVENEGAR_SENDER` (اختیاری) | با اسم، تا پنج مقدار |
| `smsir` | `SMSIR_API_KEY`، `SMSIR_SENDER` | با شماره |
| `melipayamak` | `MELIPAYAMAK_USERNAME`، `MELIPAYAMAK_API_KEY`، `MELIPAYAMAK_SENDER` | با شماره (`bodyId`) |
| `farapayamak` | `FARAPAYAMAK_USERNAME`، `FARAPAYAMAK_API_KEY`، `FARAPAYAMAK_SENDER` | با شماره (`bodyId`) |
| `farazsms` | `FARAZSMS_API_KEY`، `FARAZSMS_SENDER` | با کد |
| `payamresan` | `PAYAMRESAN_API_KEY`، `PAYAMRESAN_SENDER` | با کلید |
| `niksms` | `NIKSMS_USERNAME`، `NIKSMS_PASSWORD`، `NIKSMS_SENDER` | ندارد، از [متن](#templates-fa) استفاده کنید |
| `ghasedak` | `GHASEDAK_API_KEY`، `GHASEDAK_SENDER` (اختیاری) | با اسم |
| `magfa` | `MAGFA_USERNAME` (به شکل `username/domain`)، `MAGFA_PASSWORD`، `MAGFA_SENDER` | ندارد، از [متن](#templates-fa) استفاده کنید |
| `ippanel` | `IPPANEL_API_KEY`، `IPPANEL_SENDER` (مثل `+983000505`) | با کد |
| `asanak` | `ASANAK_USERNAME`، `ASANAK_PASSWORD`، `ASANAK_SENDER` | با شماره |
| `amoot` | `AMOOT_API_KEY`، `AMOOT_SENDER` (برای خط عمومی `public`) | با شماره |
| `msgway` | `MSGWAY_API_KEY` | با شماره. فقط پترن می‌فرستد و متن عادی ندارد |
| `najva` | `NAJVA_API_KEY`، `NAJVA_SENDER` (برای متن اختیاری) | با اسم، تا پنج مقدار |
| `mediana` | `MEDIANA_API_KEY`، `MEDIANA_SENDER` (اختیاری) | با کد |
| `raygansms` | `RAYGANSMS_USERNAME`، `RAYGANSMS_PASSWORD`، `RAYGANSMS_SENDER` | ندارد، از [متن](#templates-fa) استفاده کنید |
| `fake` | ندارد | هر پترنی |

### شماره‌ی خط

فرستنده (`SENDER`) شماره‌ی خط شماست. برنامه‌ای که فقط پترن می‌فرستد به آن نیاز ندارد، به‌جز در فراز اس‌ام‌اس، آی‌پی‌پنل و نجوا. در نجوا باید IP سرورتان را هم در پنل ثبت کنید. اگر سرویسِ انتخاب‌شده کلید نداشته باشد، برنامه در Go و Rust بالا نمی‌آید و در PHP هنگام ارسال خطا می‌دهد.

<a name="sandbox-fa"></a>

### محیط آزمایشی

محیط آزمایشی (sandbox) یک سرویس آدرس دیگری دارد:

</div>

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

<div dir="rtl">

<a name="features-fa"></a>

## امکانات هر سرویس

### از داخل پکیج

این جدول می‌گوید پکیج با هر سرویس چه کاری می‌کند. ✓ یعنی از داخل پکیج کار می‌کند و — یعنی کار نمی‌کند.

| سرویس | متن | پترن | فاصله در مقدار پترن | تماس صوتی | پیدا کردن پیام بعد از پاسخِ نرسیده |
| --- | --- | --- | --- | --- | --- |
| `kavenegar` | ✓ | ✓ | `token10`، `token20` | ✓ هر متن و پترن | ✓ |
| `smsir` | ✓ | ✓ | ✓ | — | — |
| `melipayamak` | ✓ | ✓ | ✓ | ✓ هر متن | — |
| `farapayamak` | ✓ | ✓ | ✓ | — | — |
| `farazsms` | ✓ | ✓ | ✓ | ✓ فقط کد | ✓ |
| `payamresan` | ✓ | ✓ | ✓ | ✓ فقط کد | ✓ |
| `niksms` | ✓ | — | — | — | — |
| `ghasedak` | ✓ | ✓ | ✓ | ✓ هر متن و پترن | ✓ |
| `magfa` | ✓ | — | — | — | ✓ |
| `ippanel` | ✓ | ✓ | ✓ | ✓ فقط کد | — |
| `asanak` | ✓ | ✓ | ✓ | ✓ فقط کد | — |
| `amoot` | ✓ | ✓ | ✓ | — | — |
| `msgway` | — | ✓ | ✓ | ✓ فقط پترن | — |
| `najva` | ✓ | ✓ | `token10`، `token20` | — | — |
| `mediana` | ✓ | ✓ | ✓ | ✓ فقط کد | — |
| `raygansms` | ✓ | — | — | — | — |

### معنی جدول

- **فاصله در مقدار پترن:** ✓ یعنی قانونی علیه فاصله پیدا نکردیم. بقیه‌ی محدودیت‌ها در بخش [پترن و کد ورود](#templates-fa) است.
- **پیدا کردن پیام بعد از پاسخِ نرسیده:** وقتی پاسخ سرویس نمی‌رسد، پکیج می‌تواند بفهمد پیام ارسال شده یا نه. در کاوه‌نگار این برای متن کار می‌کند، نه پترن.

### گزارش، اعتبار و بیشتر

این‌ها هم از داخل پکیج کار می‌کنند. روش استفاده در [گزارش، اعتبار و ارسال زمان‌دار](#reports-fa) است.

| سرویس | گزارش تحویل | اعتبار | پیامک دریافتی | ارسال زمان‌دار | چند شماره یکجا |
| --- | --- | --- | --- | --- | --- |
| `kavenegar` | ✓ | ✓ به ریال | ✓ | ✓ | ✓ تا ۲۰۰ |
| `smsir` | ✓ | ✓ | ✓ | ✓ از یک ساعت بعد | ✓ تا ۱۰۰ |
| `melipayamak` | ✓ | ✓ به تعداد پیام | — | — | — |
| `farapayamak` | ✓ | ✓ به تعداد پیام | — | — | — |
| `farazsms` | ✓ | ✓ به ریال | ✓ | — | — |
| `payamresan` | ✓ | ✓ به ریال | ✓ | ✓ | ✓ تا ۹۹ |
| `niksms` | ✓ | ✓ به ریال | — | — | — |
| `ghasedak` | ✓ | ✓ به ریال | ✓ | ✓ | — |
| `magfa` | ✓ | ✓ | ✓ | — | ✓ تا ۱۰۰ |
| `ippanel` | ✓ | ✓ | ✓ | ✓ | — |
| `asanak` | — | ✓ به ریال | — | — | ✓ تا ۱۰۰ |
| `amoot` | ✓ | ✓ به ریال | ✓ | — | ✓ تا ۱۰۰ |
| `msgway` | ✓ | ✓ | — | — | — |
| `najva` | ✓ | ✓ | ✓ | ✓ | ✓ تا ۱۰۰ |
| `mediana` | ✓ | ✓ | ✓ | — | — |
| `raygansms` | ✓ | ✓ | — | ✓ | — |

- **چیزی که خود سرویس نشان نداده:** مستندات آسانک شکل پاسخ گزارش تحویل را نشان نمی‌دهد و مستندات ملی‌پیامک، فراپیامک، نیک اس‌ام‌اس و رایگان اس‌ام‌اس شکل پاسخ پیامک دریافتی را. پس پکیج نمی‌تواند آن‌ها را بخواند.
- **نیک اس‌ام‌اس و آموت** هم همه‌ی پاسخ‌ها را نشان نداده‌اند. بقیه را در کدهای عمومی‌ای پیدا کردیم که از این دو استفاده می‌کنند. نیک اس‌ام‌اس می‌گوید پیام ارسال شده، ولی هیچ‌وقت نمی‌گوید به گوشی رسیده است.
- **ارسال زمان‌دار** زمانی می‌خواهد که هر دو طرف یک جور بخوانند. فراز اس‌ام‌اس، آسانک، آموت و مدیانا شکل زمان یا منطقه‌ی زمانی را ننوشته‌اند، پس پکیج از آن‌ها رد می‌شود.
- **چند شماره یکجا:** یعنی همه در یک درخواست می‌روند. جایی که — آمده، پکیج برای هر شماره یک درخواست می‌فرستد، پس [ارسال به چند شماره](#many-fa) باز هم کار می‌کند. بعضی از این سرویس‌ها هم چند شماره را یکجا قبول می‌کنند، ولی برای همه یک شناسه می‌دهند و گزارش تحویل برای هر شماره شناسه‌ی جدا می‌خواهد. راه پیام متن نمی‌فرستد.

### فقط در خود سرویس

برای این‌ها از پنل یا API خود سرویس استفاده کنید:

| سرویس | کاری که پکیج انجام نمی‌دهد |
| --- | --- |
| `melipayamak` | پیامک دریافتی، ارسال زمان‌دار، تماس با فایل صوتی |
| `farapayamak` | پیامک دریافتی، ارسال زمان‌دار |
| `farazsms` | ارسال زمان‌دار، تماس با فایل صوتی |
| `niksms` | پیامک دریافتی، ارسال زمان‌دار |
| `asanak` | گزارش تحویل، پیامک دریافتی، ارسال زمان‌دار، تماس با فایل صوتی |
| `amoot` | ارسال زمان‌دار |
| `msgway` | پیام‌رسان‌ها |
| `najva` | پیام‌رسان‌ها، ایمیل، پوش |
| `mediana` | ارسال زمان‌دار، پیام‌رسان‌ها، ایمیل |
| `raygansms` | پیامک دریافتی، پترن، با کد دسترسی |

مستندات را در دی ۱۴۰۵ خواندیم و سرویس‌ها آن را عوض می‌کنند.

<a name="templates-fa"></a>

## پترن و کد ورود

سرویس‌ها پترن را از خط خودشان می‌فرستند. سریع‌تر از متن عادی می‌رسد و به شماره‌هایی که پیامک تبلیغاتی را بسته‌اند هم می‌رسد.

### اسم گذاشتن روی پترن

پترن را در پنل سرویس بسازید و اینجا اسم دلخواه خودتان را به آن بدهید:

</div>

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

<div dir="rtl">

در PHP این فایل را با `php artisan vendor:publish --tag=payamak-config` بگیرید.

### فرستادن پترن

آن را با اسمی که رویش گذاشته‌اید بفرستید:

</div>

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

<div dir="rtl">

اگر یک سرویس دارید و جایگزین خودکار خاموش است، تنظیم لازم نیست و می‌توانید اسم خود پترن را بفرستید، مثلاً `template('login-code', ...)` در کاوه‌نگار.

### معنی id و params و text

- **`id`** اسم، شماره یا کد پترن در پنل سرویس است.
- **`params`** مقدارهایی است که سرویس می‌گیرد، به ترتیب. `CODE=code` یعنی اسمش در سرویس `CODE` است و شما به آن `code` می‌گویید. بدون `params` هر متغیر با اسم خودش فرستاده می‌شود.
- **`text`** به‌جای پترن، متن عادی را از خط خودتان می‌فرستد و متغیرها داخل آکولاد می‌آیند. برای سرویسی است که پترن ندارد: نیک اس‌ام‌اس، مگفا و رایگان اس‌ام‌اس.

کاوه‌نگار، ملی‌پیامک، فراپیامک، پیام‌رسان، آموت، راه پیام و نجوا مقدارها را به ترتیب می‌گیرند. پس پترنی که دو متغیر یا بیشتر دارد برای آن‌ها `params` می‌خواهد. راه پیام برای کد ورود جای جدایی دارد: مقداری که اسمش `code` است آنجا می‌رود و بقیه به ترتیب فرستاده می‌شوند.

### هر مقدار چه چیزی می‌تواند داشته باشد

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

### اسم‌هایی که فاصله دارند

این بخش برای کاوه‌نگار و نجواست. برای مقداری که فاصله دارد، مثل اسم آدم‌ها، در متن پترن `%token10` و در `params` عبارت `token10=name` را بنویسید. خود `%token` هم باید جایی در پترن باشد، چون کاوه‌نگار آن را اجباری کرده است. اگر مقداری بیشتر از حد مجاز فاصله داشته باشد، پکیج به‌جای فاصله‌ها فاصله‌ی نشکن (U+00A0) می‌گذارد که روی گوشی همان شکل را دارد. خط جدید هم به فاصله تبدیل می‌شود. اگر کاوه‌نگار قبول نکند، خطایی می‌گیرید که می‌گوید از `%token10` استفاده کنید.

<a name="database-fa"></a>

## پترن در پایگاه داده

اگر پترن‌ها در یک جدول باشند، مدیر سایت می‌تواند بدون انتشار نسخه‌ی جدید آن‌ها را عوض کند. پکیج برای هر پترن تابع شما را با همان اسمی که رویش گذاشته‌اید صدا می‌زند. اگر تابع چیزی پیدا نکند، پترن از تنظیمات خوانده می‌شود، پس می‌توانید هر دو را داشته باشید. جدولی اجباری نیست و پکیج هم آن را نمی‌سازد. شما تصمیم می‌گیرید پترن‌ها کجا بمانند.

### ساختن جدول

برای نمونه، یک migration برای جدولی به اسم `sms_templates` بسازید:

| ستون | نوع | مثال |
| --- | --- | --- |
| `name` | رشته | `order`، اسمی که در کد می‌نویسید |
| `provider` | رشته | `kavenegar` |
| `template_id` | رشته، پیش‌فرض خالی | `order-sent` |
| `params` | رشته، پیش‌فرض خالی | `token=number,token10=name` |
| `text` | رشته، پیش‌فرض خالی | `سفارش {number} ارسال شد.` برای سرویسی که پترن ندارد |

`name` و `provider` با هم باید یکتا (unique) باشند. هر ردیف نسخه‌ی یک سرویس از یک پترن است.

### خواندن پترن‌ها

تابعی به پکیج بدهید که ردیف‌ها را بخواند:

</div>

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

<div dir="rtl">

### کش

کش برای این است که تابع برای هر پیامِ پترن‌دار اجرا می‌شود. وقتی مدیر پترنی را ذخیره می‌کند، کلید آن را پاک کنید تا تغییر همان لحظه کار کند: در Go با `cache.Forget(ctx, "sms-template:"+name)`، در Rust با `cache::forget(&format!("sms-template:{name}")).await?` و در PHP با `Cache::forget("sms-template:$name")`.

### وقتی چیزی اشتباه است

- **اشتباه در یک ردیف**، مثلاً حروف به‌جای شماره‌ی پترن sms.ir، هنگام ارسال خطا می‌دهد، نه هنگام بالا آمدن برنامه. پس بگذارید مدیر بعد از هر تغییر یک پیام آزمایشی بفرستد.
- **اگر پایگاه داده قطع باشد** همان خطا را می‌گیرید و چیزی ارسال نمی‌شود. پکیج بی‌خبر سراغ تنظیمات نمی‌رود.
- با سرویس `fake` این تابع صدا زده نمی‌شود و لاگ اسم پترن و متغیرهایش را نشان می‌دهد.
- در جدول فقط شماره‌ی پترن و مقدارهایش هست. خود متن را باز هم باید در پنل سرویس بسازید و تأیید بگیرید، به‌جز `text`.

<a name="accounts-fa"></a>

## حساب‌ها در پایگاه داده

اگر حساب‌ها در یک جدول باشند، مدیر سایت سرویس، کلید یا ترتیب جایگزین‌ها را در پنل عوض می‌کند و نسخه‌ی جدید لازم نیست. تابعی به پکیج بدهید که آن‌ها را بخواند. پکیج برای هر پیام و هر سؤال یک بار تابع شما را صدا می‌زند و پاسخ را هیچ‌وقت نگه نمی‌دارد. پس تغییر از همان پیام بعدی کار می‌کند، حتی با Octane و در پردازش صفی که از قبل روشن است. اگر تابع چیزی پیدا نکند، تنظیمات به کار می‌رود.

### ساختن جدول

پکیج این جدول را نمی‌سازد و شما تصمیم می‌گیرید حساب‌ها کجا بمانند. برای نمونه، یک migration برای جدولی به اسم `sms_accounts` بسازید:

| ستون | نوع | نمونه |
| --- | --- | --- |
| `position` | عدد صحیح | `1`. اولین حسابی که روشن است پیام را می‌فرستد و بعدی‌ها به ترتیب جایگزین آن هستند |
| `provider` | رشته، یکتا | `kavenegar`، یکی از اسم‌های [سرویس‌ها](#providers-fa) یا [سرویس خودتان](#own-fa) |
| `username` | رشته، پیش‌فرض خالی | برای سرویس‌هایی که لازم دارند |
| `key` | متن | کلید API یا رمز، رمزنگاری‌شده |
| `sender` | رشته، پیش‌فرض خالی | `2000500666` |
| `low_credit` | عدد صحیح، پیش‌فرض ۰ | `500000` برای [هشدار](#low-credit-fa). صفر یعنی بدون هشدار |
| `disabled` | بولی، پیش‌فرض false | حساب را خاموش می‌کند |

کلیدها را مثل نمونه‌ی زیر رمزنگاری‌شده نگه دارید تا کسی با یک نسخه از پایگاه داده نتواند از حساب شما پیام بفرستد.

### خواندن حساب‌ها

</div>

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

<div dir="rtl">

### این حساب‌ها چه چیزی را عوض می‌کنند

- جای `PAYAMAK_PROVIDER`، `PAYAMAK_FAILOVER` و متغیرهای هر سرویس را می‌گیرند. بقیه‌ی تنظیمات، مثل زمان انتظار، سر جایشان می‌مانند.
- **از حساب خاموش** رد می‌شویم، حتی اگر کد شما با `via` اسمش را آورده باشد. اولین حساب روشن جایش را می‌گیرد. باز هم می‌توانید وضعیت پیام‌هایی را که با آن فرستاده‌اید بپرسید.
- **اشتباه**، مثلاً حسابی که کلید ندارد، هنگام ارسال خطا می‌دهد، نه هنگام بالا آمدن برنامه. پس بگذارید مدیر بعد از هر تغییر یک پیام آزمایشی بفرستد.
- **اگر پایگاه داده قطع باشد** همان خطا را می‌گیرید و چیزی ارسال نمی‌شود. پکیج بی‌خبر سراغ تنظیمات نمی‌رود.
- تابع برای هر پیام اجرا می‌شود. اگر پاسخش را در کش می‌گذارید، وقتی مدیر حسابی را ذخیره می‌کند کلیدش را پاک کنید و کشی داشته باشید که بین همه‌ی پردازش‌ها مشترک باشد.
- بررسی ساعتی اعتبار همیشه در زمان‌بند هست و فقط از حساب‌هایی می‌پرسد که `low_credit` دارند.
- `url` هم هست، برای [محیط آزمایشی](#sandbox-fa).

<a name="calls-fa"></a>

## تماس صوتی

تماس صوتی یک متن یا کد ورود را برای کسی که گوشی را برمی‌دارد می‌خواند. وقتی پیامک نمی‌رسد به کار می‌آید، مثلاً برای دکمه‌ی «کد را با تماس بگو».

### گرفتن تماس

</div>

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

<div dir="rtl">

### هر سرویس چه می‌خواند

نُه سرویس تماس صوتی دارند و هر کدام چیز متفاوتی می‌خواند:

| چه می‌خواند | سرویس‌ها |
| --- | --- |
| هر متنی | کاوه‌نگار، قاصدک، ملی‌پیامک |
| فقط کد، مثل `4821` | فراز اس‌ام‌اس، پیام‌رسان، آی‌پی‌پنل، آسانک، مدیانا |
| پترن | کاوه‌نگار، قاصدک، راه پیام |

در مستندات هفت سرویس دیگر تماس صوتی نیست: sms.ir، فراپیامک، نیک اس‌ام‌اس، مگفا، آموت، نجوا و رایگان اس‌ام‌اس. سرویسی که نتواند تماس بگیرد رد می‌شود و اگر جایگزین خودکار روشن باشد نوبت سرویس بعدی است. اگر هیچ‌کدام نتوانند، چیزی ارسال نمی‌شود و خطا دلیل هر کدام را می‌گوید.

### کد ورود برای همه‌ی سرویس‌ها

کد ورود پترنی می‌خواهد که برای هر سرویس یک نسخه داشته باشد:

</div>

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

<div dir="rtl">

### قانون‌های تماس

- تماس صوتی فرستنده (`SENDER`) نمی‌خواهد.
- **کاوه‌نگار** در پترنِ تماس فقط مقدار عددی را می‌خواند و پترن باید در پنل آن برای تماس مجاز باشد.
- **قاصدک** اسم مقدارها را `param1` تا `param10` گذاشته است. یک مقدار اسم نمی‌خواهد و برای بیشتر از یکی `params` را بنویسید، مثل `param1=number`.
- **ملی‌پیامک** می‌خواهد متن اعراب داشته باشد تا درست خوانده شود.
- **کد** بهتر است چهار تا هشت رقم باشد و با صفر شروع نشود، چون فراز اس‌ام‌اس و پیام‌رسان فقط همین طول را قبول می‌کنند و فراز اس‌ام‌اس صفرِ اول را رد می‌کند.
- رسید یعنی سرویس تماس را قبول کرده، نه اینکه کسی جواب داده است.
- در نوتیفیکیشن به‌جای پیام یک تماس برگردانید: در Go `payamak.Message{Text: "4821", Voice: true}`، در Rust `Message::call("4821")` و در PHP `Message::call('4821')`.

<a name="reports-fa"></a>

## گزارش، اعتبار و ارسال زمان‌دار

پکیج می‌تواند درباره‌ی پیام‌ها و حسابتان از سرویس بپرسد، یا پیامی را به آن بدهد تا بعداً ارسال کند. اینکه هر سرویس کدام را دارد در [امکانات هر سرویس](#features-fa) است.

### ارسال زمان‌دار

</div>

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

<div dir="rtl">

- فقط متن می‌تواند منتظر بماند. در پترن، برای آن سرویس `text` بنویسید.
- سرویسی که ارسال زمان‌دار ندارد رد می‌شود و اگر جایگزین خودکار روشن باشد نوبت سرویس بعدی است. اگر هیچ‌کدام نتوانند، چیزی ارسال نمی‌شود و خطا می‌گیرید.
- sms.ir زمانی از یک ساعت تا ۳۶۵ روز بعد را قبول می‌کند و نجوا از یک دقیقه بعد.
- وقتی پیام به سرویس رسید، پکیج نمی‌تواند آن را پس بگیرد. اگر می‌خواهید پترن را بعداً بفرستید یا شاید پشیمان شوید، به‌جای این یک [نوتیفیکیشن در صف](#notifications-fa) را با تأخیر بفرستید. این روش با همه‌ی سرویس‌ها کار می‌کند.

### وضعیت پیام

رسید یعنی سرویس پیام را قبول کرده است. برای اینکه بدانید به گوشی رسیده، کمی بعد بپرسید:

</div>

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

<div dir="rtl">

| وضعیت | معنی |
| --- | --- |
| `pending` | پیام هنوز پیش سرویس است یا منتظر زمانش است |
| `sent` | پیام به مخابرات رسیده است |
| `delivered` | پیام به گوشی رسیده است |
| `undelivered` | پیام به مخابرات رسیده ولی به گوشی نرسیده است |
| `blocked` | صاحب شماره این نوع پیام را بسته است |
| `failed` | پیام ارسال نشده یا لغو شده است |
| `unknown` | سرویس نمی‌داند، یا پاسخی داده که پکیج نمی‌شناسد |

- برای پرسیدن در یک درخواست دیگر، سرویس و شناسه‌ی رسید را نگه دارید. [پیام‌های ذخیره‌شده](#stored-fa) و [رویدادها](#events-fa) هر دو را دارند.
- کاوه‌نگار تا ۴۸ ساعت بعد از پیام پاسخ می‌دهد و مگفا تا ۲۴ ساعت.
- این برای متن و پترن است. مستندات نمی‌گوید برای تماس صوتی هم کار می‌کند یا نه.

### اعتبار

</div>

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

<div dir="rtl">

مقدار همیشه عدد صحیح است و پول همیشه به ریال: پکیج تومانِ فراز اس‌ام‌اس را به ریال تبدیل می‌کند و کسری ریال را کنار می‌گذارد. ملی‌پیامک و فراپیامک تعداد پیام را می‌گویند، پس واحدشان `messages` است. اگر مستندات سرویس واحد را نگفته باشد، واحد خالی است.

برای پرسیدن از همه‌ی سرویس‌هایی که در تنظیمات کلید دارند:

</div>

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

<div dir="rtl">

دستور `payamak:credit` همین را در ترمینال نشان می‌دهد:

</div>

```text
Provider    Credit        Alert at  Status
kavenegar   1500032 rial  500000    OK
smsir       120           200       Low
```

<div dir="rtl">

سرویسی که جواب ندهد به‌جای اعتبار خطا دارد.

<a name="low-credit-fa"></a>

### هشدار کم شدن اعتبار

برای هر سرویسی که می‌خواهید، بنویسید اعتبار به چه عددی برسد تا خبرتان کند:

</div>

```ini
# .env
KAVENEGAR_LOW_CREDIT=500000
SMSIR_LOW_CREDIT=200
PAYAMAK_LOW_CREDIT_NUMBERS=09121234567,09351234567
```

<div dir="rtl">

- عدد باید صحیح و به همان واحد اعتبار باشد، که برای پول ریال است. واحدها در [جدول امکانات](#features-fa) است.
- بعد از آن، پکیج خودش هر ساعت `payamak:credit --alert` را اجرا می‌کند. زمان‌بند (scheduler) برنامه‌ی شما باید روشن باشد، مثل هر کار زمان‌بندی‌شده‌ی دیگر.
- وقتی اعتبار به آن عدد برسد، یک هشدار در لاگ نوشته می‌شود. با `PAYAMAK_LOW_CREDIT_LOG=false` خاموش می‌شود.
- شماره‌های `PAYAMAK_LOW_CREDIT_NUMBERS` پیامک می‌گیرند. حساب خالی نمی‌تواند این پیامک را بفرستد، پس [جایگزین خودکار](#failover-fa) را روشن کنید.
- هر هشدار یک بار می‌آید و فقط وقتی تکرار می‌شود که اعتبار در این بین از آن عدد بالاتر رفته باشد. این در کش می‌ماند، پس کشی داشته باشید که بین همه‌ی پردازش‌ها مشترک باشد، نه کشی که در حافظه است.
- در PHP، اگر `config/payamak.php` را قبل از نسخه‌ی 0.4 منتشر کرده‌اید، `low_credit` را از فایل پکیج به حساب‌های آن اضافه کنید.

برای ایمیل یا هر نوتیفیکیشن دیگر، به `CreditLow` گوش دهید و [نوتیفیکیشن خودتان](#notifications-fa) را بفرستید:

</div>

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

<div dir="rtl">

### پیامک‌های دریافتی

</div>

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

<div dir="rtl">

- هر بار حداکثر ۱۰۰ پیام برمی‌گردد. آن را در یک کار زمان‌بندی‌شده اجرا کنید.
- **هر چه گرفتید ذخیره کنید.** کاوه‌نگار، نجوا، sms.ir، پیام‌رسان و آموت هر پیام را فقط یک بار می‌دهند. فراز اس‌ام‌اس، آی‌پی‌پنل و مدیانا هر بار جدیدترین پیام‌ها را دوباره می‌دهند. برای قاصدک و مگفا مستندات روشن نیست.
- پیام در همه‌ی سرویس‌ها شناسه دارد، به‌جز sms.ir، فراز اس‌ام‌اس و مگفا. با شناسه، پیام‌هایی را که قبلاً گرفته‌اید رد کنید.
- کاوه‌نگار، قاصدک و نجوا شماره‌ی خط (`SENDER`) را لازم دارند.

### وقتی سرویس پاسخ نمی‌دهد

در Go خطای `*payamak.RequestError`، در Rust `Error::Request` و در PHP `RequestFailed` می‌گیرید که سرویس، دلیل و [کد خطا](#codes-fa) را دارد. چیزی ارسال نشده، پس دوباره پرسیدن بی‌خطر است. اینجا جایگزین خودکار وجود ندارد، چون پاسخ را فقط همان سرویس می‌داند. اگر پکیج نتواند چیزی را از سرویسی بپرسد، خطا `InvalidError`، `Error::Invalid` یا `InvalidSettings` است.

### در تست

[سرویس fake تست](#tests-fa) به این سؤال‌ها هم پاسخ می‌دهد. وضعیت پیام `delivered` است، مگر اینکه چیز دیگری بگویید:

</div>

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

<div dir="rtl">

<a name="failover-fa"></a>

## جایگزین خودکار

تا وقتی سرویس‌های بعدی را ننویسید، خاموش است:

</div>

```ini
# .env
PAYAMAK_PROVIDER=kavenegar
PAYAMAK_FAILOVER=smsir,melipayamak
```

<div dir="rtl">

هر پیام اول به کاوه‌نگار می‌رود. ادامه‌ی کار به پاسخ آن بستگی دارد:

| چه شد | مثال | پکیج چه می‌کند |
| --- | --- | --- |
| سرویس پیام را رد کرد | اعتبار ندارید، کلید اشتباه است، درخواست زیاد است | سراغ سرویس بعدی می‌رود |
| اتصال برقرار نشد | سرویس قطع است یا آدرسش پیدا نمی‌شود | سراغ سرویس بعدی می‌رود |
| مشکل از شماره است | شماره اشتباه است یا در لیست سیاه است | متوقف می‌شود، چون هیچ سرویسی نباید آن را بفرستد |
| پاسخ نرسید | تایم‌اوت، HTTP 500 | اگر بشود، وضعیت پیام را از سرویس می‌پرسد. اگر نشود متوقف می‌شود تا کسی پیام را دو بار نگیرد |

وقتی پاسخ نرسد، کاوه‌نگار (برای متن) و فراز اس‌ام‌اس پیام تکراری را می‌شناسند و پیام‌رسان، قاصدک و مگفا درخواستی برای پیدا کردن پیام دارند. بقیه‌ی سرویس‌ها این امکان را ندارند.

کد ورود فرق دارد: دو بار رسیدنش بهتر از نرسیدن است. این را برای یک پیام مثل نمونه‌ی زیر روشن کنید، یا برای همه‌ی پیام‌ها با `PAYAMAK_ALLOW_DUPLICATES=true`.

</div>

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

<div dir="rtl">

این خط‌ها به ترتیب: اول با sms.ir بفرست، بعد از سرویس اصلی سراغ این دو برو، جایگزین خودکار را خاموش کن، و بعد از پاسخِ نرسیده هم ادامه بده.

پترن فقط از سرویس‌هایی می‌رود که نسخه‌ای از آن دارند، پس برای هر سرویس جایگزین هم یک نسخه بگذارید. هر سرویسی که خطا بدهد با دلیل و [کدش](#codes-fa) و بدون شماره‌ی گیرنده در لاگ می‌آید.

<a name="errors-fa"></a>

## خطاها

سه نوع خطا داریم:

- **پیام اشتباه است:** شماره، متن یا پترن ایراد دارد و از هیچ سرویسی چیزی خواسته نشده است.
- **ارسال نشد:** هیچ سرویسی پیام را نفرستاد. دلیل هر سرویس در خطا هست و تلاش دوباره مشکلی ندارد. اگر مشکل از شماره باشد، `recipient` روشن است.
- **معلوم نیست:** شاید سرویسی پیام را فرستاده باشد. با تلاش دوباره ممکن است پیام دو بار برسد.

</div>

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

<div dir="rtl">

هر درخواست تا ۱۰ ثانیه طول می‌کشد (`PAYAMAK_TIMEOUT`) و هر سرویس جایگزین هم ۱۰ ثانیه‌ی خودش را دارد. پیامی را که صفحه نباید منتظرش بماند در صف بگذارید.

<a name="codes-fa"></a>

### کد هر خطا

متن `reason` را سرویس نوشته و برای خواندن است. برای متن یا هشدار خودتان از `failure` استفاده کنید که هر تلاش آن را دارد:

| کد | چه شده |
| --- | --- |
| `unreachable` | سرویس در دسترس نبود یا گفت قطع یا شلوغ است |
| `rate_limited` | درخواست یا پیام فعلاً زیاد است |
| `no_credit` | اعتبار حساب کافی نیست |
| `invalid_key` | کلید، نام کاربری یا رمز اشتباه است |
| `template_missing` | سرویس این پترن را ندارد یا تأیید نکرده است |
| `refused` | مشکل از شماره است |
| `no_answer` | پاسخ نرسید یا خوانده نشد، پس شاید پیام ارسال شده باشد |
| `rejected` | دلیل دیگر، مثل خط فرستنده‌ی اشتباه. `reason` می‌گوید کدام |

</div>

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

<div dir="rtl">

کدها از مستندات هر سرویس آمده‌اند. سرویسی که برای چیزی، مثلاً حساب خالی، کد جدا ندارد `rejected` می‌دهد. اگر پیام با جایگزین خودکار ارسال شود، رویداد [`MessageSent`](#events-fa) تلاش‌های قبل از آن را هم دارد. پس حساب خالی‌ای را که پشت جایگزین خودکار پنهان مانده هم می‌بینید.

<a name="notifications-fa"></a>

## نوتیفیکیشن و صف

### شماره‌ی کاربر

اول بگویید شماره‌ی کاربر کجاست:

</div>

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

<div dir="rtl">

### نوشتن نوتیفیکیشن

بعد نوتیفیکیشن را بنویسید:

</div>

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

<div dir="rtl">

### فرستادن نوتیفیکیشن

و آن را بفرستید:

</div>

```go
err := notification.Queue(ctx, notifications.OrderSent{Number: "1405"}, user)
```

```rust
laravel::notification::to(&user).queue(OrderSent { number: "1405".into() }).await?;
```

```php
$user->notify(new OrderSent('1405'));
```

<div dir="rtl">

### صف و قانون‌های دیگر

- برای ارسال بدون صف، در Go از `notification.Send` و در Rust از `.send()` استفاده کنید و در PHP `ShouldQueue` را بردارید.
- کاربری که شماره ندارد رد می‌شود.
- در PHP می‌توانید بدون کاربر هم به یک شماره بفرستید: `Notification::route('payamak', '09121234567')->notify(...)`.
- صف بعد از خطایی که تکرارش مشکلی ندارد دوباره تلاش می‌کند. وقتی پاسخ نرسیده باشد دوباره تلاش نمی‌کند. PHP در این حالت خطا را گزارش می‌کند و کار را تمام می‌کند.

<a name="fake-fa"></a>

## سرویس fake

`PAYAMAK_PROVIDER=fake` حالت پیش‌فرض است. چیزی ارسال نمی‌کند و هزینه‌ای ندارد. هر پیام در لاگ می‌آید. در برنامه‌تان کد ورود بخواهید و آن را همان‌جا بخوانید.

اگر می‌خواهید پیام‌ها را به‌جای لاگ در یک صفحه ببینید، [جدول](#stored-fa) را منتشر کنید، و صفحه‌ی آماده‌ی پکیج را هم اگر خواستید.

ببینید برنامه‌تان با خطا چه می‌کند:

</div>

```ini
# .env
PAYAMAK_FAKE_RESULT=failed        # هیچ سرویسی پیام را نفرستاد
PAYAMAK_FAKE_RESULT=unconfirmed   # پاسخ سرویس نرسید
```

<div dir="rtl">

<a name="tests-fa"></a>

## تست

### تست فرستادن پیام

</div>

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

<div dir="rtl">

هیچ درخواستی فرستاده نمی‌شود، ولی شماره یا پترن اشتباه باز هم خطا می‌دهد. در Go پکیج `github.com/spirket/laravel-payamak/payamaktest` را import کنید.

### تست جایگزین خودکار

می‌توانید برای هر سرویس مشکل بسازید:

| Go | Rust | PHP | |
| --- | --- | --- | --- |
| `sms.Fail("kavenegar")` | `sms.fail_at("kavenegar")` | `$sms->fail('kavenegar')` | کاوه‌نگار پیام را رد می‌کند و نوبت سرویس بعدی می‌شود |
| `sms.FailWith(payamak.FailureNoCredit, "kavenegar")` | `sms.fail_at_with("kavenegar", Failure::NoCredit)` | `$sms->failWith(Failure::NoCredit, 'kavenegar')` | همان، با [کد یک خطا](#codes-fa) |
| `sms.Refuse("kavenegar")` | `sms.refuse_at("kavenegar")` | `$sms->refuse('kavenegar')` | کاوه‌نگار می‌گوید مشکل از شماره است |
| `sms.LoseAnswer("kavenegar")` | `sms.lose_answer_at("kavenegar")` | `$sms->loseAnswer('kavenegar')` | پاسخ کاوه‌نگار نمی‌رسد |
| `sms.Fail()` | `sms.fail()` | `$sms->fail()` | همه‌ی سرویس‌ها خطا می‌دهند. دو مورد بالا هم همین‌طور کار می‌کنند |
| `sms.Work()` | `sms.work()` | `$sms->work()` | همه‌ی سرویس‌ها دوباره کار می‌کنند |

### دیدن پیام‌ها

| Go | Rust | PHP | |
| --- | --- | --- | --- |
| `sms.Sent()` | `sms.sent()` | `$sms->sent()` | پیام‌ها، با سرویس هر کدام |
| `sms.AssertNothingSent()` | `sms.assert_nothing_sent()` | `$sms->assertNothingSent()` | اگر پیامی ارسال شده باشد تست خطا می‌دهد |

<a name="own-fa"></a>

## سرویس دلخواه خودتان

### نوشتن سرویس

</div>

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

<div dir="rtl">

### استفاده از آن

حالا `PAYAMAK_PROVIDER=mypanel`، جایگزین خودکار، پترن و تست با آن کار می‌کنند. برای پترن، `text` خالی است و اسم پترن و مقدارهایش در delivery هست. اگر مشکل از شماره است، `payamak.Refused(...)`، `ProviderError::Refused(...)` یا `Result::refused(...)` برگردانید تا سراغ سرویس بعدی نرود. اگر پیام به دلیلی ارسال نشد که [کد](#codes-fa) دارد، کد را هم بدهید: `payamak.Rejected(reason, payamak.FailureNoCredit)`، `ProviderError::Rejected(Failure::NoCredit, reason)` یا `Result::rejected($reason, Failure::NoCredit)`.

### اضافه کردن تماس صوتی

برای [تماس صوتی](#calls-fa) در Go متد `Call` را هم بنویسید (`payamak.Caller`)، در Rust خط `const CALLS: bool = true` را اضافه کنید و در `send` به `delivery.voice` نگاه کنید، و در PHP از `Negahi\Payamak\Contracts\Caller` استفاده کنید. بدون آن، تماس از سرویس شما رد می‌شود.

<a name="events-fa"></a>

## رویدادها

`MessageSent` شماره، پیام، رسید و تلاش‌های ناموفق قبل از آن را دارد و `MessageFailed` شماره، پیام و خطا را. `CreditLow` برای [کم شدن اعتبار](#low-credit-fa) است. خطای listener گزارش می‌شود، ولی ارسال پیام را خراب نمی‌کند.

</div>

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

<div dir="rtl">

<a name="stored-fa"></a>

## ذخیره‌ی پیام‌ها

پکیج می‌تواند همه‌ی پیام‌ها را در یک جدول نگه دارد، برای گزارش یا برای صفحه‌ای که در زمان توسعه پیام‌ها را نشان می‌دهد. همه‌ی این‌ها خاموش است و هیچ‌کدام خودبه‌خود نمی‌آید: پایگاه داده‌ی برنامه‌ی شما فقط با migrationهای خود برنامه ساخته می‌شود.

### چه چیزی را می‌توانید منتشر کنید

| | PHP | Go و Rust |
| --- | --- | --- |
| **migrationها** | `php artisan vendor:publish --tag=payamak-migrations` | `laravel payamak:publish migrations` |
| **صفحه** | `php artisan vendor:publish --tag=payamak-views` | `laravel payamak:publish views` |
| **تنظیمات** | `php artisan vendor:publish --tag=payamak-config` | در کد |

با انتشار، فایل‌ها در برنامه‌ی شما کپی می‌شوند و از آن به بعد مال شما هستند. فایلی که از قبل هست دست نمی‌خورد.

### نگه داشتن پیام‌ها

1. migrationها را منتشر کنید و `migrate` را اجرا کنید.
2. در `.env` بنویسید `PAYAMAK_STORE=true`.

| ستون | |
| --- | --- |
| `to` | شماره |
| `text`، `template`، `vars` | چیزی که ارسال شد |
| `voice` | آیا تماس صوتی بود |
| `status` | `sent`، `failed` یا `unconfirmed` |
| `provider`، `provider_id` | سرویسی که پیام را فرستاد و شماره‌ی پیام در آن |
| `error` | دلیل خطا |
| `created_at` | زمان، به وقت UTC |

در این حالت شماره‌ی کاربران و کدهای ورود در جدول می‌ماند، پس ردیف‌های قدیمی را مرتب پاک کنید. `sent` یعنی سرویس پیام را قبول کرده، نه اینکه پیام به گوشی رسیده است.

### پیام‌ها به شکل JSON

پکیج یک handler دارد که ۵۰ پیام آخرِ ذخیره‌شده را برمی‌گرداند. مسیری برایش اضافه نمی‌کند، پس آدرس را خودتان انتخاب کنید:

</div>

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

<div dir="rtl">

پاسخش این شکلی است:

</div>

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

<div dir="rtl">

**پیام‌ها می‌توانند کد ورود داشته باشند**، پس این مسیر را مثل بالا فقط در محیط local اضافه کنید، یا پشت ورودی بگذارید که فقط تیم خودتان دارد.

### صفحه

اگر نمی‌خواهید صفحه‌ی خودتان را بسازید، صفحه‌ی پکیج را منتشر کنید و همان‌جا به آن هم آدرس بدهید. پیام‌ها را از `/payamak` می‌خواند، که در خود فایل ثابتی است که می‌توانید عوضش کنید، و خودش به‌روز می‌شود:

</div>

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

<div dir="rtl">

<a name="settings-fa"></a>

## تنظیمات

| متغیر | پیش‌فرض | |
| --- | --- | --- |
| `PAYAMAK_PROVIDER` | `fake` | سرویس اول |
| `PAYAMAK_FAILOVER` | خالی | سرویس‌های بعدی، با ویرگول انگلیسی. خالی یعنی خاموش |
| `PAYAMAK_ALLOW_DUPLICATES` | `false` | بعد از پاسخِ نرسیده هم ادامه بده، حتی اگر پیام دو بار برسد |
| `PAYAMAK_TIMEOUT` | `10` | بیشترین زمان یک درخواست، به ثانیه |
| `PAYAMAK_FAKE_RESULT` | `sent` | پاسخ سرویس fake: `sent`، `failed` یا `unconfirmed` |
| `PAYAMAK_LOW_CREDIT_LOG` | `true` | وقتی [اعتبار کم شد](#low-credit-fa) در لاگ هشدار بنویس |
| `PAYAMAK_LOW_CREDIT_NUMBERS` | خالی | شماره‌هایی که برای آن پیامک می‌گیرند، با ویرگول انگلیسی |
| `PAYAMAK_STORE` | `false` | پیام‌ها را در [جدولی که منتشر کرده‌اید](#stored-fa) نگه دار |

متغیرهای هر سرویس در بخش [سرویس‌ها](#providers-fa) است و هر کدام می‌تواند `<PROVIDER>_LOW_CREDIT` هم داشته باشد، مثل `KAVENEGAR_LOW_CREDIT`. در کد، تنظیمات در Go داخل `payamak.New(func(cfg *payamak.Config) { ... })`، در Rust در بخش `PayamakConfig` و در PHP در `config/payamak.php` است.

پکیج تنظیمات را برای هر پیام دوباره می‌خواند، و [حساب‌های پایگاه داده‌ی شما](#accounts-fa) بر این‌ها مقدم‌اند.

<a name="before-live"></a>

## قبل از استفاده‌ی واقعی

1. سرویس واقعی را تنظیم کنید و یک پیام به گوشی خودتان بفرستید، یک بار متن و یک بار هر پترن.
2. همین کار را با `Via`، `via` یا `->via()` برای هر سرویس جایگزین هم بکنید، و اگر تماس صوتی دارید برای آن هم.
3. اگر سرویسی پاسخی داد که پکیج نمی‌شناسد، پاسخ را بدون کلیدتان در [issueها](https://github.com/spirket/laravel-payamak/issues) بنویسید.

پاسخی که پکیج نتواند بخواند «معلوم نیست» حساب می‌شود، نه «ارسال شد».

<a name="limit-fa"></a>

### محدود کردن درخواست کد

هر کسی می‌تواند با صفحه‌ای که کد ورود می‌فرستد اعتبار شما را خالی کند، کافی است برای شماره‌های زیاد کد بخواهد. پکیج فقط شماره را می‌بیند، پس محدودیت را در برنامه‌ی خودتان بگذارید که می‌داند چه کسی درخواست داده است. لاراول ابزارش را دارد:

</div>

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

<div dir="rtl">

- محدودیت اول برای کسی است که درخواست می‌دهد و دومی نمی‌گذارد یک شماره پیام زیادی بگیرد. عددهای 30 و 5 را برای برنامه‌ی خودتان تنظیم کنید. در اینترنت موبایل خیلی‌ها یک IP مشترک دارند، پس عدد اول را خیلی کم نگذارید.
- قبل از این، بررسی کنید که شماره به شکل `09121234567` نوشته شده باشد. وگرنه هر شکل نوشتن شماره جدا شمرده می‌شود.
- اگر برنامه پشت load balancer یا CDN است، trusted proxyها را در لاراول تنظیم کنید. بدون آن IP همه یکی است.
- اگر چیزی از این‌ها رد شد، [هشدار کم شدن اعتبار](#low-credit-fa) خبرتان می‌کند.

<a name="notes-fa"></a>

## خوب است بدانید

- ملی‌پیامک، فراپیامک، نیک اس‌ام‌اس، آسانک و پیام‌رسان کلید را داخل درخواست می‌گیرند، کاوه‌نگار آن را در آدرس می‌گیرد و نجوا هم کلید و هم متن پیام را در آدرس، چون API آن‌ها این‌طور است. پکیج این‌ها را در خطاها و لاگ خودش نمی‌آورد.

## مجوز

یکی از پکیج‌های [اسپرکت](https://spirket.github.io/fa/)، ساختهٔ [مرتضی نگهی](https://github.com/m-negahi). [MIT](LICENSE).

</div>
