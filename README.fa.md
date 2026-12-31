<div dir="rtl">

# ارسال پیامک و کد تأیید در لاراول | Laravel Payamak

پکیج Laravel Payamak ارسال پیامک و تماس صوتی را از طریق ۱۶ سرویس ایرانی با یک API در اختیار شما می‌گذارد. برای ارسال کد تأیید می‌توانید الگو و سرویس جایگزین تعریف کنید. سرویس را در `.env` انتخاب می‌کنید و با تغییر آن، کد شما تغییر نمی‌کند. این پکیج با [Laravel برای PHP](https://github.com/laravel/framework) نسخه‌های ۱۰ تا ۱۳، [Laravel Go](https://github.com/laravel/go-framework) و [Laravel Rust](https://github.com/laravel/rust-framework) کار می‌کند. [English](README.md)

سرویس‌های پشتیبانی‌شده عبارت‌اند از کاوه‌نگار، sms.ir، ملی‌پیامک، فراپیامک، فراز اس‌ام‌اس، پیام‌رسان، نیک اس‌ام‌اس، قاصدک، مگفا، آی‌پی‌پنل، آسانک، آموت، راه پیام، نجوا، مدیانا و رایگان اس‌ام‌اس. می‌توانید [سرویس دلخواه خودتان](#own-fa) را هم اضافه کنید.

- **جایگزین خودکار (failover):** اگر سرویسی پیام را رد کند یا در دسترس نباشد، سرویس بعدی آن را ارسال می‌کند. پیامی که احتمال دارد ارسال شده باشد، دوباره ارسال نمی‌شود.
- **پترن:** یک نام دلخواه برای هر پترن در همه‌ی سرویس‌ها، از تنظیمات یا از دیتابیس خودتان.
- **تماس صوتی:** نُه سرویس می‌توانند کد ورود را برای مخاطب بخوانند.
- **گزارش و اعتبار:** گزارش تحویل، اعتبار حساب، هشدار کمبود اعتبار، پیامک‌های دریافتی و ارسال زمان‌بندی‌شده، هر جا که سرویس آن را مستند کرده باشد.
- **ارسال گروهی:** ارسال یک متن به چند شماره، با نتیجه‌ی جداگانه برای هر شماره.
- **کد خطا:** هر خطا یک کد مانند `no_credit` دارد تا متن و هشدار خودتان را بر اساس آن بنویسید.
- **حساب‌ها از دیتابیس:** مدیر سایت بدون انتشار نسخه‌ی جدید، سرویس یا کلید را تغییر می‌دهد.
- **هماهنگ با لاراول:** نوتیفیکیشن، صف و ایونت، سرویس `fake` برای زمان توسعه و fake برای تست.

این پکیج هیچ جدول، مسیر یا صفحه‌ای به برنامه‌ی شما اضافه نمی‌کند. هر بخشی را که لازم دارید، خودتان منتشر می‌کنید.

## فهرست

[نصب](#install-fa) · [ارسال پیامک](#send-fa) · [سرویس‌ها](#providers-fa) · [امکانات سرویس‌ها](#features-fa) · [پترن و کد ورود](#templates-fa) · [پترن‌ها در دیتابیس](#database-fa) · [حساب‌ها در دیتابیس](#accounts-fa) · [تماس صوتی](#calls-fa) · [گزارش، اعتبار و زمان‌بندی](#reports-fa) · [جایگزین خودکار](#failover-fa) · [مدیریت خطاها](#errors-fa) · [نوتیفیکیشن و صف](#notifications-fa) · [سرویس fake](#fake-fa) · [تست](#tests-fa) · [سرویس دلخواه](#own-fa) · [ایونت‌ها](#events-fa) · [ذخیره‌ی پیام‌ها](#stored-fa) · [تنظیمات](#settings-fa) · [آماده‌سازی برای محیط واقعی](#before-live) · [مهاجرت از kavenegar/laravel](#migrate-fa) · [به‌روزرسانی](#upgrade-fa) · [نکته‌های امنیتی](#notes-fa)

<a name="install-fa"></a>

## نصب

پکیج را در برنامه‌ی خود نصب کنید:

</div>

```sh go
go get github.com/spirket/laravel-payamak
```

```sh rust
cargo add laravel-payamak
```

```sh php
composer require spirket/laravel-payamak
```

<div dir="rtl">

در PHP، لاراول سرویس‌پروایدر پکیج را خودش پیدا می‌کند و کار دیگری لازم نیست. در Go و Rust، پکیج را در برنامه ثبت کنید:

</div>

```go
// bootstrap/app.go
import (
	"github.com/spirket/laravel-payamak"
	"go.laravel.com"
)

func Options() laravel.Options {
	return laravel.Options{
		// محتوای فعلی را نگه دارید و پکیج را اضافه کنید:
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
    // محتوای فعلی را نگه دارید و پکیج را اضافه کنید:
    Application::configure().with_providers(|providers| {
        providers.add(PayamakServiceProvider::new());
    })
}
```

<div dir="rtl">

تا زمانی که سرویسی تنظیم نکرده باشید، پکیج از سرویس `fake` استفاده می‌کند که چیزی ارسال نمی‌کند. برای ارسال واقعی، سرویس و کلید آن را در `.env` بنویسید:

</div>

```ini
# .env
PAYAMAK_PROVIDER=kavenegar
KAVENEGAR_API_KEY=your-key
KAVENEGAR_SENDER=2000500666
```

<div dir="rtl">

همچنین می‌توانید [حساب‌ها را در دیتابیس نگه دارید](#accounts-fa) تا مدیر سایت آن‌ها را از پنل تغییر دهد.

> [!NOTE]
> پکیج دیتابیس شما را تغییر نمی‌دهد و مسیری اضافه نمی‌کند. برای نگه داشتن سابقه‌ی پیام‌ها یا خواندن آن‌ها در یک صفحه هنگام توسعه، [مایگریشن‌ها و صفحه را منتشر کنید](#stored-fa).

<a name="send-fa"></a>

## ارسال پیامک

برای ارسال پیامک، شماره را به `To` و متن را به `Send` بدهید. رسیدی که برمی‌گردد مشخص می‌کند کدام سرویس پیام را پذیرفته و چه شناسه‌ای به آن داده است:

</div>

```go
import payamak "github.com/spirket/laravel-payamak"

receipt, err := payamak.To("09121234567").Send(r, "سفارش شما ارسال شد.")
if err != nil {
	return web.Fail(err)
}
// مقدار receipt.Provider برابر "kavenegar" و receipt.ID شناسه‌ی پیام در آن است.
```

```rust
let receipt = laravel_payamak::to("09121234567").send("سفارش شما ارسال شد.").await?;
// مقدار receipt.provider برابر "kavenegar" و receipt.id شناسه‌ی پیام در آن است.
```

```php
use Negahi\Payamak\Facades\Payamak;

$receipt = Payamak::to('09121234567')->send('سفارش شما ارسال شد.');
// مقدار $receipt->provider برابر "kavenegar" و $receipt->id شناسه‌ی پیام در آن است.
```

<div dir="rtl">

شماره را به هر یک از شکل‌های رایج می‌توانید بنویسید: `09121234567`، `+98 912 123 4567`، `00989121234567` یا `۰۹۱۲۱۲۳۴۵۶۷`. فقط شماره‌ی موبایل ایران پذیرفته می‌شود.

اگر پیام ارسال نشود، خطایی می‌گیرید که دلیل آن و بی‌خطر بودن تلاش دوباره را مشخص می‌کند. بخش [مدیریت خطاها](#errors-fa) را ببینید.

<a name="many-fa"></a>

### ارسال یک متن به چند شماره

برای ارسال یک متن به چند شماره از `SendEach` استفاده کنید. هر شماره نتیجه‌ی جداگانه‌ای دارد، بنابراین خطای یک شماره نتیجه‌ی بقیه را پنهان نمی‌کند:

</div>

```go
results, err := payamak.To("09121234567", "09351234567").SendEach(ctx, "فردا تعطیل هستیم.")
if err != nil {
	return err // چیزی ارسال نشده است، مثلاً چون یکی از شماره‌ها اشتباه است.
}
for _, sent := range results {
	if sent.Err != nil {
		slog.ErrorContext(ctx, "A text wasn't sent.", "error", sent.Err)
	}
	// در غیر این صورت، sent.Receipt رسید شماره‌ی sent.To است.
}
```

```rust
let results = laravel_payamak::to_many(["09121234567", "09351234567"])
    .send_each("فردا تعطیل هستیم.")
    .await?; // خطا در اینجا یعنی چیزی ارسال نشده است، مثلاً چون یکی از شماره‌ها اشتباه است.
for sent in &results {
    if let Err(error) = &sent.result {
        println!("a text wasn't sent: {error}");
    }
    // در غیر این صورت، sent.result رسید شماره‌ی sent.to را دارد.
}
```

```php
// خطا در اینجا یعنی چیزی ارسال نشده است، مثلاً چون یکی از شماره‌ها اشتباه است.
$results = Payamak::to('09121234567', '09351234567')->sendEach('فردا تعطیل هستیم.');
foreach ($results as $sent) {
    if ($sent->error !== null) {
        report($sent->error);
    }
    // در غیر این صورت، $sent->receipt رسید شماره‌ی $sent->to است.
}
```

<div dir="rtl">

هر شماره یک ردیف در [پیام‌های ذخیره‌شده](#stored-fa) و یک [ایونت](#events-fa) جداگانه دارد. شماره‌ی تکراری، متن را فقط یک بار دریافت می‌کند.

هفت سرویس چند شماره را در یک درخواست می‌پذیرند، هر بار حداکثر ۲۰۰ شماره. برای بقیه‌ی سرویس‌ها، پکیج به ازای هر شماره یک درخواست می‌فرستد. سقف هر سرویس در [جدول امکانات](#more-fa) آمده است. اگر [جایگزین خودکار](#failover-fa) روشن باشد، سرویس بعدی فقط شماره‌هایی را می‌گیرد که ارسال نشده‌اند.

اگر سرویس برای یک شماره خطا بدهد، بقیه‌ی شماره‌ها همچنان متن را دریافت می‌کنند. پکیج فقط وقتی ارسال با یک سرویس را متوقف می‌کند که مشکل از خود سرویس باشد:

- بعد از یک پاسخ که می‌گوید حساب اعتبار ندارد یا کلید اشتباه است
- بعد از ۳ درخواست پشت سر هم که وصل نشده‌اند یا پاسخ روشنی نگرفته‌اند
- بعد از ۵ درخواست پشت سر هم با پاسخ «درخواست بیش از حد»
- بعد از ۲۰ درخواست پشت سر هم که به دلیل دیگری رد شده‌اند

شماره‌های باقی‌مانده به سرویس بعدی می‌روند. اگر سرویس بعدی وجود نداشته باشد، نتیجه‌ی آن‌ها خطا است و ارسال دوباره به آن‌ها مشکلی ندارد.

این متد فقط متن ارسال می‌کند. برای ارسال پترن به چند نفر، برای هر کدام یک [نوتیفیکیشن](#notifications-fa) در صف بگذارید.

> [!WARNING]
> برای هزاران شماره، این متد را در یک job داخل صف اجرا کنید و تلاش دوباره (retry) را برای آن job خاموش کنید. اگر job دوباره اجرا شود، متن دوباره به همه‌ی شماره‌ها ارسال می‌شود.

سرویسی که هر بار یک شماره می‌گیرد، برای یک لیست بلند به چند دقیقه زمان نیاز دارد و هر job محدودیت زمانی دارد. لیست را به jobهای حدود ۱۰۰۰ شماره‌ای تقسیم کنید و به آن‌ها زمان کافی بدهید. اگر [ذخیره‌ی پیام‌ها](#stored-fa) روشن باشد، ردیف‌ها در طول ارسال نوشته می‌شوند. اگر worker در میانه‌ی کار متوقف شود، جدول نشان می‌دهد متن به چه کسانی ارسال شده است، به‌جز حدود یک ثانیه‌ی آخر.

<a name="providers-fa"></a>

## سرویس‌ها

<a name="variables-fa"></a>

### متغیرهای هر سرویس

یکی از نام‌های این جدول را در `PAYAMAK_PROVIDER` بنویسید و متغیرهای همان سرویس را در `.env` تنظیم کنید:

| نام | متغیرها | پترن |
| --- | --- | --- |
| `kavenegar` | `KAVENEGAR_API_KEY`، `KAVENEGAR_SENDER` (اختیاری) | با نام، تا پنج مقدار |
| `smsir` | `SMSIR_API_KEY`، `SMSIR_SENDER` | با شماره |
| `melipayamak` | `MELIPAYAMAK_USERNAME`، `MELIPAYAMAK_API_KEY`، `MELIPAYAMAK_SENDER` | با شماره (`bodyId`) |
| `farapayamak` | `FARAPAYAMAK_USERNAME`، `FARAPAYAMAK_API_KEY`، `FARAPAYAMAK_SENDER` | با شماره (`bodyId`) |
| `farazsms` | `FARAZSMS_API_KEY`، `FARAZSMS_SENDER` | با کد |
| `payamresan` | `PAYAMRESAN_API_KEY`، `PAYAMRESAN_SENDER` | با کلید |
| `niksms` | `NIKSMS_USERNAME`، `NIKSMS_PASSWORD`، `NIKSMS_SENDER` | ندارد، از [متن](#templates-fa) استفاده کنید |
| `ghasedak` | `GHASEDAK_API_KEY`، `GHASEDAK_SENDER` (اختیاری) | با نام |
| `magfa` | `MAGFA_USERNAME` (به شکل `username/domain`)، `MAGFA_PASSWORD`، `MAGFA_SENDER` | ندارد، از [متن](#templates-fa) استفاده کنید |
| `ippanel` | `IPPANEL_API_KEY`، `IPPANEL_SENDER` (مثل `+983000505`) | با کد |
| `asanak` | `ASANAK_USERNAME`، `ASANAK_PASSWORD`، `ASANAK_SENDER` | با شماره |
| `amoot` | `AMOOT_API_KEY`، `AMOOT_SENDER` (برای خط عمومی `public`) | با شماره |
| `msgway` | `MSGWAY_API_KEY` | با شماره. فقط پترن می‌فرستد و متن عادی ندارد |
| `najva` | `NAJVA_API_KEY`، `NAJVA_SENDER` (برای متن اختیاری) | با نام، تا پنج مقدار |
| `mediana` | `MEDIANA_API_KEY`، `MEDIANA_SENDER` (اختیاری) | با کد |
| `raygansms` | `RAYGANSMS_USERNAME`، `RAYGANSMS_PASSWORD`، `RAYGANSMS_SENDER` | ندارد، از [متن](#templates-fa) استفاده کنید |
| `fake` | ندارد | هر پترنی |

اگر سرویس انتخاب‌شده کلید نداشته باشد، برنامه در Go و Rust اجرا نمی‌شود. در PHP هنگام ارسال خطا می‌گیرید.

### خط فرستنده

فرستنده (`SENDER`) شماره‌ی خط شماست. اگر برنامه‌ی شما فقط پترن ارسال می‌کند، به آن نیاز ندارید؛ به‌جز در فراز اس‌ام‌اس، آی‌پی‌پنل و نجوا. در نجوا باید آدرس IP سرور را هم در پنل ثبت کنید.

<a name="sandbox-fa"></a>

### استفاده از محیط آزمایشی

بعضی سرویس‌ها یک محیط آزمایشی (sandbox) با آدرس جداگانه دارند. برای استفاده از آن، آدرس همان حساب را تغییر دهید:

</div>

```go
// bootstrap/app.go
// داخل Options:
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
        // بقیه‌ی خط‌ها را نگه دارید.
        'url' => 'https://www.payam-resan.com/uapi/v4/sandbox',
    ],
],
```

<div dir="rtl">

<a name="features-fa"></a>

## امکانات سرویس‌ها

### امکانات پشتیبانی‌شده در پکیج

این جدول نشان می‌دهد که با هر سرویس، چه کارهایی را از طریق پکیج می‌توانید انجام دهید. ✓ یعنی پکیج از آن پشتیبانی می‌کند و — یعنی پشتیبانی نمی‌کند.

| سرویس | متن | پترن | فاصله در مقدار پترن | تماس صوتی | پیدا کردن پیام بعد از پاسخ نرسیده |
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

### توضیح ستون‌ها

- **فاصله در مقدار پترن:** ✓ یعنی در مستندات سرویس قانونی علیه فاصله نیامده است. بقیه‌ی محدودیت‌ها در بخش [محدودیت مقدارهای پترن](#values-fa) آمده است.
- **پیدا کردن پیام بعد از پاسخ نرسیده:** وقتی پاسخ سرویس نمی‌رسد، پکیج می‌تواند مشخص کند که پیام ارسال شده است یا نه. در کاوه‌نگار این امکان برای متن وجود دارد و برای پترن وجود ندارد.

<a name="more-fa"></a>

### گزارش، اعتبار و امکانات دیگر

روش استفاده از این امکانات در [گزارش، اعتبار و زمان‌بندی](#reports-fa) و [ارسال یک متن به چند شماره](#many-fa) توضیح داده شده است.

| سرویس | گزارش تحویل | اعتبار | پیامک دریافتی | ارسال زمان‌بندی‌شده | چند شماره در یک درخواست |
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

- **گزارش تحویل و پیامک دریافتی:** پکیج نمی‌تواند پاسخی را که سرویس مستند نکرده است بخواند. گزارش تحویل در آسانک، و پیامک دریافتی در ملی‌پیامک، فراپیامک، نیک اس‌ام‌اس و رایگان اس‌ام‌اس چنین وضعیتی دارند.
- **نیک اس‌ام‌اس و آموت** فقط بخشی از پاسخ‌ها را مستند کرده‌اند. بقیه از کدهای عمومی‌ای به دست آمده که از این دو سرویس استفاده می‌کنند. نیک اس‌ام‌اس ارسال پیام را گزارش می‌دهد، اما رسیدن آن به گوشی را گزارش نمی‌دهد.
- **ارسال زمان‌بندی‌شده:** فراز اس‌ام‌اس، آسانک، آموت و مدیانا قالب زمان یا منطقه‌ی زمانی را مستند نکرده‌اند، بنابراین پکیج با آن‌ها پیامی زمان‌بندی نمی‌کند.
- **چند شماره در یک درخواست:** ✓ یعنی همه‌ی شماره‌ها در یک درخواست فرستاده می‌شوند. برای سرویس‌هایی که — دارند، پکیج به ازای هر شماره یک درخواست می‌فرستد و [ارسال به چند شماره](#many-fa) همچنان کار می‌کند. بعضی از این سرویس‌ها چند شماره را می‌پذیرند، اما برای همه فقط یک شناسه می‌دهند، در حالی که گزارش تحویل برای هر شماره یک شناسه لازم دارد. راه پیام متن ارسال نمی‌کند.

### امکانات خارج از پکیج

برای این موارد از پنل یا API خود سرویس استفاده کنید:

| سرویس | کاری که پکیج انجام نمی‌دهد |
| --- | --- |
| `melipayamak` | پیامک دریافتی، ارسال زمان‌بندی‌شده، تماس با فایل صوتی |
| `farapayamak` | پیامک دریافتی، ارسال زمان‌بندی‌شده |
| `farazsms` | ارسال زمان‌بندی‌شده، تماس با فایل صوتی |
| `niksms` | پیامک دریافتی، ارسال زمان‌بندی‌شده |
| `asanak` | گزارش تحویل، پیامک دریافتی، ارسال زمان‌بندی‌شده، تماس با فایل صوتی |
| `amoot` | ارسال زمان‌بندی‌شده |
| `msgway` | پیام‌رسان‌ها |
| `najva` | پیام‌رسان‌ها، ایمیل، پوش |
| `mediana` | ارسال زمان‌بندی‌شده، پیام‌رسان‌ها، ایمیل |
| `raygansms` | پیامک دریافتی، پترن، با کد دسترسی |

این اطلاعات بر اساس مستندات هر سرویس در دی ۱۴۰۵ است.

<a name="templates-fa"></a>

## پترن و کد ورود

پترن متنی است که سرویس از قبل تایید کرده است و آن را از خط خودش ارسال می‌کند. به همین دلیل سریع‌تر از متن عادی می‌رسد و به شماره‌هایی هم که پیامک تبلیغاتی را مسدود کرده‌اند ارسال می‌شود. برای کد ورود و وضعیت سفارش از پترن استفاده کنید.

### تعریف پترن

پترن را در پنل سرویس بسازید. سپس در تنظیمات، یک نام دلخواه به آن بدهید و شناسه‌ی آن در سرویس را بنویسید:

</div>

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

<div dir="rtl">

در PHP ابتدا فایل تنظیمات را منتشر کنید:

</div>

```sh
php artisan vendor:publish --tag=payamak-config
```

<div dir="rtl">

### ارسال پترن

پترن را با همان نام و مقدار هر متغیر ارسال کنید:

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

اگر فقط یک سرویس دارید و جایگزین خودکار خاموش است، تعریف پترن در تنظیمات لازم نیست. می‌توانید نام پترن در خود سرویس را بنویسید، مثلاً `template('login-code', ...)` در کاوه‌نگار.

### گزینه‌های پترن

- **`id`** نام، شماره یا کد پترن در پنل سرویس است.
- **`params`** فهرست مقدارهایی است که سرویس به ترتیب دریافت می‌کند. `CODE=code` یعنی نام متغیر در سرویس `CODE` است و شما آن را `code` می‌نامید. بدون `params`، هر متغیر با نام خودش فرستاده می‌شود.
- **`text`** به‌جای پترن، یک متن عادی را از خط خودتان ارسال می‌کند و متغیرها داخل آکولاد نوشته می‌شوند. از آن برای سرویس‌هایی استفاده کنید که پترن ندارند: نیک اس‌ام‌اس، مگفا و رایگان اس‌ام‌اس.

کاوه‌نگار، ملی‌پیامک، فراپیامک، پیام‌رسان، آموت، راه پیام و نجوا مقدارها را بر اساس ترتیب می‌خوانند. برای این سرویس‌ها، پترنی که دو متغیر یا بیشتر دارد باید `params` داشته باشد. راه پیام برای کد ورود یک فیلد جداگانه دارد: مقداری که نامش `code` است در آن قرار می‌گیرد و بقیه به ترتیب فرستاده می‌شوند.

<a name="values-fa"></a>

### محدودیت مقدارهای پترن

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

### مقدارهای دارای فاصله

کاوه‌نگار و نجوا فقط در بعضی از توکن‌ها فاصله را می‌پذیرند. برای مقداری مانند نام افراد، در متن پترن `%token10` و در `params` عبارت `token10=name` را بنویسید. کاوه‌نگار وجود `%token` را هم در پترن اجباری کرده است.

اگر تعداد فاصله‌ها از حد مجاز توکن بیشتر باشد، پکیج به‌جای آن‌ها فاصله‌ی نشکن (U+00A0) می‌گذارد که روی گوشی همان شکل را دارد. خط جدید هم به فاصله تبدیل می‌شود. اگر کاوه‌نگار مقدار را نپذیرد، متن خطا استفاده از `%token10` را پیشنهاد می‌کند.

<a name="database-fa"></a>

## پترن‌ها در دیتابیس

می‌توانید پترن‌ها را در جدولی از دیتابیس خودتان نگه دارید تا مدیر سایت بدون انتشار نسخه‌ی جدید آن‌ها را تغییر دهد. پکیج تابع شما را با نام پترن صدا می‌زند. اگر تابع چیزی برنگرداند، پترن از تنظیمات خوانده می‌شود، پس می‌توانید از هر دو روش با هم استفاده کنید.

### ساخت جدول

پکیج این جدول را نمی‌سازد. برای نمونه، می‌توانید یک مایگریشن برای جدولی با نام `sms_templates` بنویسید که هر ردیف آن، نسخه‌ی یک سرویس از یک پترن باشد:

| ستون | نوع | مثال |
| --- | --- | --- |
| `name` | رشته | `order`، نامی که در کد می‌نویسید |
| `provider` | رشته | `kavenegar` |
| `template_id` | رشته، پیش‌فرض خالی | `order-sent` |
| `params` | رشته، پیش‌فرض خالی | `token=number,token10=name` |
| `text` | رشته، پیش‌فرض خالی | `سفارش {number} ارسال شد.` برای سرویسی که پترن ندارد |

روی `name` و `provider` با هم یک ایندکس یکتا (unique) بگذارید.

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
// داخل Options:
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
// داخل with_providers:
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

این تابع برای هر پیامی که پترن دارد اجرا می‌شود، بنابراین نمونه‌ی بالا نتیجه را ۱۰ دقیقه در کش نگه می‌دارد. وقتی مدیر سایت پترنی را ذخیره می‌کند، کلید آن را از کش پاک کنید تا تغییر بلافاصله اعمال شود:

</div>

```go
cache.Forget(ctx, "sms-template:"+name)
```

```rust
cache::forget(&format!("sms-template:{name}")).await?;
```

```php
Cache::forget("sms-template:$name");
```

<div dir="rtl">

### خطا در پترن‌های ذخیره‌شده

- اشتباه در یک ردیف، مانند نوشتن حروف به‌جای شماره‌ی پترن sms.ir، هنگام ارسال خطا می‌دهد و نه هنگام اجرای برنامه. امکانی فراهم کنید که مدیر بعد از هر تغییر یک پیام آزمایشی ارسال کند.
- اگر دیتابیس در دسترس نباشد، خطای آن را می‌گیرید و چیزی ارسال نمی‌شود. پکیج در این حالت از تنظیمات استفاده نمی‌کند.
- سرویس `fake` تابع شما را صدا نمی‌زند. نام پترن و متغیرهای آن در لاگ نوشته می‌شود.
- جدول فقط شناسه‌ی پترن و مقدارهای آن را دارد. متن پترن را باید در پنل سرویس بسازید و تایید بگیرید، مگر اینکه از `text` استفاده کنید.

<a name="accounts-fa"></a>

## حساب‌ها در دیتابیس

می‌توانید حساب سرویس‌ها را در جدولی از دیتابیس خودتان نگه دارید تا مدیر سایت، سرویس، کلید یا ترتیب جایگزین‌ها را از پنل تغییر دهد. پکیج برای هر پیام یا هر پرسش، یک بار تابع شما را صدا می‌زند و نتیجه را نگه نمی‌دارد. به همین دلیل هر تغییر از پیام بعدی اعمال می‌شود، حتی با Octane یا در queue workerای که از قبل در حال اجراست. اگر تابع چیزی برنگرداند، پکیج از تنظیمات استفاده می‌کند.

### ساخت جدول

پکیج این جدول را نمی‌سازد. برای نمونه، می‌توانید یک مایگریشن برای جدولی با نام `sms_accounts` بنویسید:

| ستون | نوع | مثال |
| --- | --- | --- |
| `position` | عدد صحیح | `1`. اولین حساب فعال پیام را ارسال می‌کند و حساب‌های بعدی به ترتیب جایگزین آن هستند |
| `provider` | رشته، یکتا | `kavenegar`، یکی از نام‌های [سرویس‌ها](#providers-fa) یا [سرویس خودتان](#own-fa) |
| `username` | رشته، پیش‌فرض خالی | برای سرویس‌هایی که لازم دارند |
| `key` | متن | کلید API یا رمز، رمزنگاری‌شده |
| `sender` | رشته، پیش‌فرض خالی | `2000500666` |
| `low_credit` | عدد صحیح، پیش‌فرض ۰ | `500000` برای [هشدار](#low-credit-fa). مقدار صفر یعنی بدون هشدار |
| `disabled` | بولی، پیش‌فرض false | حساب را غیرفعال می‌کند |

> [!WARNING]
> کلیدها را مانند نمونه‌ی زیر رمزنگاری‌شده نگه دارید. در غیر این صورت، هر کسی که نسخه‌ای از دیتابیس شما داشته باشد می‌تواند از حساب شما پیام ارسال کند.

### خواندن حساب‌ها

تابعی به پکیج بدهید که حساب‌ها را به ترتیب برگرداند:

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
// داخل Options:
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
// داخل with_providers:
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

### رفتار حساب‌های ذخیره‌شده

- این حساب‌ها جایگزین `PAYAMAK_PROVIDER`، `PAYAMAK_FAILOVER` و متغیرهای هر سرویس می‌شوند. بقیه‌ی تنظیمات، مانند زمان انتظار، همچنان اعمال می‌شوند.
- از حساب غیرفعال استفاده نمی‌شود، حتی اگر کد شما با `via` نام آن را آورده باشد. اولین حساب فعال جای آن را می‌گیرد. وضعیت پیام‌هایی را که قبلاً با آن ارسال شده‌اند همچنان می‌توانید بپرسید.
- اشتباه در حساب، مانند نداشتن کلید، هنگام ارسال خطا می‌دهد و نه هنگام اجرای برنامه. امکانی فراهم کنید که مدیر بعد از هر تغییر یک پیام آزمایشی ارسال کند.
- اگر دیتابیس در دسترس نباشد، خطای آن را می‌گیرید و چیزی ارسال نمی‌شود. پکیج در این حالت از تنظیمات استفاده نمی‌کند.
- اگر نتیجه‌ی تابع را در کش می‌گذارید، هنگام ذخیره‌ی حساب کلید آن را پاک کنید و از کشی استفاده کنید که بین همه‌ی پردازش‌ها مشترک باشد.
- بررسی ساعتی اعتبار همیشه در زمان‌بند وجود دارد و فقط از حساب‌هایی می‌پرسد که `low_credit` دارند.
- برای استفاده از [محیط آزمایشی](#sandbox-fa)، `url` را هم برگردانید.

<a name="calls-fa"></a>

## تماس صوتی

تماس صوتی یک متن یا کد ورود را برای کسی که پاسخ می‌دهد می‌خواند. وقتی پیامک نمی‌رسد از آن استفاده کنید، برای نمونه پشت دکمه‌ی «دریافت کد با تماس».

### برقراری تماس

برای خواندن متن از `Call` و برای خواندن پترن از `CallTemplate` استفاده کنید:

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

رسید یعنی سرویس تماس را پذیرفته است، نه اینکه کسی به آن پاسخ داده باشد. تماس صوتی به خط فرستنده نیاز ندارد.

### محتوای قابل خواندن در هر سرویس

نُه سرویس تماس صوتی دارند و هر کدام محتوای متفاوتی را می‌پذیرند:

| محتوا | سرویس‌ها |
| --- | --- |
| هر متنی | `kavenegar`، `ghasedak`، `melipayamak` |
| فقط کد، مثل `4821` | `farazsms`، `payamresan`، `ippanel`، `asanak`، `mediana` |
| پترن | `kavenegar`، `ghasedak`، `msgway` |

در مستندات هفت سرویس دیگر تماس صوتی وجود ندارد: sms.ir، فراپیامک، نیک اس‌ام‌اس، مگفا، آموت، نجوا و رایگان اس‌ام‌اس. اگر جایگزین خودکار روشن باشد، پکیج از سرویسی که نمی‌تواند تماس بگیرد عبور می‌کند. اگر هیچ سرویسی نتواند، چیزی ارسال نمی‌شود و دلیل هر سرویس در خطا می‌آید.

### کد ورود با تماس صوتی

برای خواندن کد ورود با هر یک از این سرویس‌ها، پترنی تعریف کنید که برای هر سرویس یک نسخه داشته باشد:

</div>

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

<div dir="rtl">

### قوانین هر سرویس

- **کاوه‌نگار** در پترن تماس فقط مقدارهای عددی را می‌خواند. پترن باید در پنل آن برای تماس مجاز شده باشد.
- **قاصدک** مقدارها را `param1` تا `param10` می‌نامد. یک مقدار نیازی به نام ندارد. برای بیشتر از یک مقدار، `params` را تنظیم کنید، مانند `param1=number`.
- **ملی‌پیامک** برای خواندن درست، به متن اعراب‌دار نیاز دارد.
- **فراز اس‌ام‌اس و پیام‌رسان** کدهای چهار تا هشت رقمی را می‌پذیرند و فراز اس‌ام‌اس کدی را که با صفر شروع شود رد می‌کند. کدها را مطابق هر دو قانون بسازید.

برای برقراری تماس از داخل [نوتیفیکیشن](#notifications-fa)، به‌جای متن یک تماس برگردانید:

</div>

```go
payamak.Message{Text: "4821", Voice: true}
```

```rust
Message::call("4821")
```

```php
Message::call('4821');
```

<div dir="rtl">

<a name="reports-fa"></a>

## گزارش، اعتبار و زمان‌بندی

می‌توانید درباره‌ی پیام‌ها و حساب خود از سرویس بپرسید، یا پیامی را برای ارسال در زمان دیگری به آن بسپارید. [جدول امکانات](#more-fa) نشان می‌دهد هر سرویس از کدام موارد پشتیبانی می‌کند.

### زمان‌بندی پیام

برای ارسال متن در زمانی دیگر، زمان را به `At` بدهید:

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

- فقط متن را می‌توان زمان‌بندی کرد. برای پترن، گزینه‌ی `text` را برای آن سرویس بنویسید.
- پکیج از سرویسی که زمان‌بندی ندارد عبور می‌کند و جایگزین خودکار به سراغ سرویس بعدی می‌رود. اگر هیچ سرویسی نتواند، چیزی ارسال نمی‌شود و خطا می‌گیرید.
- sms.ir زمانی بین یک ساعت تا ۳۶۵ روز بعد را می‌پذیرد و نجوا از یک دقیقه بعد.

بعد از اینکه سرویس پیام را گرفت، نمی‌توانید آن را لغو کنید. برای زمان‌بندی پترن، یا برای اینکه امکان لغو داشته باشید، یک [نوتیفیکیشن در صف](#notifications-fa) را با تأخیر ارسال کنید. این روش با همه‌ی سرویس‌ها کار می‌کند.

### گزارش تحویل

رسید یعنی سرویس پیام را پذیرفته است. برای اطلاع از رسیدن پیام به گوشی، کمی بعد وضعیت آن را بپرسید:

</div>

```go
receipt, err := payamak.To(mobile).Send(ctx, text)
// مدتی بعد، با همان رسید:
status, err := payamak.Status(ctx, receipt)
if status == payamak.DeliveryDelivered {
	// پیام به گوشی رسیده است.
}
```

```rust
use laravel_payamak::DeliveryStatus;

let receipt = laravel_payamak::to(mobile).send(text).await?;
// مدتی بعد، با همان رسید:
if laravel_payamak::status(&receipt).await? == DeliveryStatus::Delivered {
    // پیام به گوشی رسیده است.
}
```

```php
use Negahi\Payamak\DeliveryStatus;

$receipt = Payamak::to($mobile)->send($text);
// مدتی بعد، با همان رسید:
if (Payamak::status($receipt) === DeliveryStatus::Delivered) {
    // پیام به گوشی رسیده است.
}
```

<div dir="rtl">

| وضعیت | معنی |
| --- | --- |
| `pending` | پیام هنوز نزد سرویس است یا در انتظار زمان ارسال است |
| `sent` | پیام به مخابرات رسیده است |
| `delivered` | پیام به گوشی رسیده است |
| `undelivered` | پیام به مخابرات رسیده اما به گوشی نرسیده است |
| `blocked` | صاحب شماره این نوع پیام را مسدود کرده است |
| `failed` | پیام ارسال نشده یا لغو شده است |
| `unknown` | سرویس وضعیت را نمی‌داند، یا پاسخ آن برای پکیج ناشناخته است |

برای پرسیدن وضعیت در درخواستی دیگر، نام سرویس و شناسه‌ی رسید را نگه دارید. [پیام‌های ذخیره‌شده](#stored-fa) و [ایونت‌ها](#events-fa) هر دو را دارند. کاوه‌نگار تا ۴۸ ساعت و مگفا تا ۲۴ ساعت بعد از ارسال پاسخ می‌دهند.

گزارش تحویل برای متن و پترن کار می‌کند. سرویس‌ها مستند نکرده‌اند که برای تماس صوتی هم کار می‌کند یا نه.

<a name="credit-fa"></a>

### اعتبار حساب

برای خواندن اعتبار یک سرویس، `Credit` را با نام آن فراخوانی کنید:

</div>

```go
balance, err := payamak.Credit(ctx, payamak.Kavenegar)
// مقدار balance.Amount برابر 1500032 و balance.Unit برابر "rial" است.
```

```rust
let balance = laravel_payamak::credit("kavenegar").await?;
// مقدار balance.amount برابر 1500032 و balance.unit برابر "rial" است.
```

```php
$balance = Payamak::credit('kavenegar');
// مقدار $balance->amount برابر 1500032 و $balance->unit برابر "rial" است.
```

<div dir="rtl">

مقدار اعتبار عدد صحیح است و پول همیشه به ریال است. پکیج تومان فراز اس‌ام‌اس را به ریال تبدیل و کسر ریال را حذف می‌کند. ملی‌پیامک و فراپیامک تعداد پیام را برمی‌گردانند و واحد آن‌ها `messages` است. اگر سرویس واحد را مستند نکرده باشد، واحد خالی است.

برای خواندن اعتبار همه‌ی سرویس‌هایی که کلید دارند از `Credits` استفاده کنید. سرویسی که پاسخ ندهد، به‌جای اعتبار یک خطا دارد:

</div>

```go
credits, err := payamak.Credits(ctx)
for _, credit := range credits {
	// شامل credit.Provider، credit.Balance، credit.Low() و در صورت پاسخ ندادن سرویس credit.Err
}
```

```rust
for credit in laravel_payamak::credits().await? {
    // شامل credit.provider، credit.is_low() و credit.result که اعتبار یا خطا را دارد
}
```

```php
foreach (Payamak::credits() as $credit) {
    // شامل $credit->provider، $credit->balance، $credit->isLow() و در صورت پاسخ ندادن سرویس $credit->error
}
```

<div dir="rtl">

دستور `payamak:credit` همین فهرست را در ترمینال چاپ می‌کند:

</div>

```text
Provider    Credit        Alert at  Status
kavenegar   1500032 rial  500000    OK
smsir       120           200       Low
```

<div dir="rtl">

<a name="low-credit-fa"></a>

### هشدار کمبود اعتبار

برای هر سرویسی که می‌خواهید زیر نظر باشد، مقداری را بنویسید که با رسیدن به آن هشدار بگیرید:

</div>

```ini
# .env
KAVENEGAR_LOW_CREDIT=500000
SMSIR_LOW_CREDIT=200
PAYAMAK_LOW_CREDIT_NUMBERS=09121234567,09351234567
```

<div dir="rtl">

این مقدار یک عدد صحیح و به واحد [اعتبار همان سرویس](#credit-fa) است که برای پول، ریال است. پکیج هر ساعت `payamak:credit --alert` را اجرا می‌کند. زمان‌بند (scheduler) برنامه‌ی شما باید مثل هر کار زمان‌بندی‌شده‌ی دیگر در حال اجرا باشد.

وقتی اعتبار به این مقدار برسد، دو اتفاق می‌افتد:

- یک هشدار در لاگ نوشته می‌شود. برای خاموش کردن آن، `PAYAMAK_LOW_CREDIT_LOG=false` را تنظیم کنید.
- شماره‌های `PAYAMAK_LOW_CREDIT_NUMBERS` پیامک می‌گیرند. حساب بدون اعتبار نمی‌تواند این پیامک را ارسال کند، پس [جایگزین خودکار](#failover-fa) را روشن کنید.

اگر پیامک به هیچ‌کدام از شماره‌ها ارسال نشود، بررسی بعدی دوباره آن را می‌فرستد. در غیر این صورت، هر هشدار یک بار ارسال می‌شود و فقط زمانی تکرار می‌شود که اعتبار در این فاصله از آن مقدار بالاتر رفته باشد. این وضعیت در کش می‌ماند، بنابراین از کشی استفاده کنید که بین همه‌ی پردازش‌ها مشترک است و نه کش داخل حافظه.

برای ارسال ایمیل یا نوتیفیکیشن دیگر، به ایونت `CreditLow` گوش دهید و [نوتیفیکیشن خودتان](#write-fa) را ارسال کنید:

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

// سپس آن را به All در listeners/listeners.go اضافه کنید:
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

برای خواندن پیام‌هایی که به خط شما ارسال شده‌اند، `Received` را در یک کار زمان‌بندی‌شده فراخوانی کنید. هر بار حداکثر ۱۰۰ پیام برمی‌گردد:

</div>

```go
messages, err := payamak.Received(ctx, payamak.Kavenegar)
for _, message := range messages {
	// مقدار message.From برابر "09121234567" و message.Text متن فرستنده است.
}
```

```rust
for message in laravel_payamak::received("kavenegar").await? {
    // مقدار message.from برابر "09121234567" و message.text متن فرستنده است.
}
```

```php
foreach (Payamak::received('kavenegar') as $message) {
    // مقدار $message->from برابر "09121234567" و $message->text متن فرستنده است.
}
```

<div dir="rtl">

> [!WARNING]
> همه‌ی پیام‌هایی را که می‌گیرید ذخیره کنید. کاوه‌نگار، نجوا، sms.ir، پیام‌رسان و آموت هر پیام را فقط یک بار برمی‌گردانند.

فراز اس‌ام‌اس، آی‌پی‌پنل و مدیانا هر بار جدیدترین پیام‌ها را دوباره برمی‌گردانند. قاصدک و مگفا مستند نکرده‌اند که کدام رفتار را دارند. برای رد کردن پیام‌های تکراری، شناسه‌ی آن‌ها را مقایسه کنید. همه‌ی سرویس‌ها به‌جز sms.ir، فراز اس‌ام‌اس و مگفا شناسه می‌دهند.

کاوه‌نگار، قاصدک و نجوا به شماره‌ی خط شما در متغیر `SENDER` نیاز دارند.

### خطای این درخواست‌ها

وقتی سرویس پاسخ ندهد، در Go خطای `*payamak.RequestError`، در Rust خطای `Error::Request` و در PHP خطای `RequestFailed` می‌گیرید که نام سرویس، دلیل و [کد خطا](#codes-fa) را دارد. این درخواست‌ها چیزی ارسال نمی‌کنند، پس تکرار آن‌ها بی‌خطر است. در اینجا جایگزین خودکار وجود ندارد، چون پاسخ را فقط همان سرویس دارد.

اگر پکیج نتواند چنین پرسشی را از یک سرویس بپرسد، خطای `InvalidError`، `Error::Invalid` یا `InvalidSettings` می‌گیرید.

### تست این درخواست‌ها

[fake مخصوص تست](#tests-fa) به این درخواست‌ها هم پاسخ می‌دهد. وضعیت همه‌ی پیام‌ها `delivered` است، مگر اینکه وضعیت دیگری تنظیم کنید:

</div>

```go
sms.Report(payamak.DeliveryBlocked)                                      // وضعیت همه‌ی پیام‌ها
sms.Credit(payamak.Balance{Amount: 5000, Unit: "rial"})                  // اعتبار همه‌ی سرویس‌ها
sms.Receive(payamak.ReceivedMessage{From: "09121234567", Text: "سلام"})  // یک پیامک دریافتی که یک بار برمی‌گردد
```

```rust
sms.report(DeliveryStatus::Blocked);  // وضعیت همه‌ی پیام‌ها
sms.credit(balance);                  // اعتبار همه‌ی سرویس‌ها
sms.receive([message]);               // یک پیامک دریافتی که یک بار برمی‌گردد
```

```php
$sms->reportAs(DeliveryStatus::Blocked);  // وضعیت همه‌ی پیام‌ها
$sms->setCredit($balance);                // اعتبار همه‌ی سرویس‌ها
$sms->receive($message);                  // یک پیامک دریافتی که یک بار برمی‌گردد
```

<div dir="rtl">

<a name="failover-fa"></a>

## جایگزین خودکار

با جایگزین خودکار (failover)، اگر سرویس اول نتواند پیام را ارسال کند، سرویس دوم آن را ارسال می‌کند. این امکان خاموش است تا زمانی که سرویس‌های بعدی را بنویسید:

</div>

```ini
# .env
PAYAMAK_PROVIDER=kavenegar
PAYAMAK_FAILOVER=smsir,melipayamak
```

<div dir="rtl">

هر پیام ابتدا به کاوه‌نگار می‌رود. ادامه‌ی کار به پاسخ آن بستگی دارد:

| اتفاق | مثال | واکنش پکیج |
| --- | --- | --- |
| سرویس پیام را رد کرد | نداشتن اعتبار، کلید اشتباه، درخواست بیش از حد | سرویس بعدی را امتحان می‌کند |
| اتصال برقرار نشد | قطع بودن سرویس یا پیدا نشدن آدرس آن | سرویس بعدی را امتحان می‌کند |
| مشکل از شماره است | شماره‌ی اشتباه یا لیست سیاه | متوقف می‌شود، چون هیچ سرویسی نباید آن را ارسال کند |
| پاسخ نرسید | تایم‌اوت، HTTP 500 | در صورت امکان وضعیت پیام را از سرویس می‌پرسد. در غیر این صورت متوقف می‌شود تا پیام دو بار ارسال نشود |

وقتی پاسخ نرسد، پکیج در پنج سرویس می‌تواند نتیجه را مشخص کند. کاوه‌نگار (برای متن) و فراز اس‌ام‌اس پیام تکراری را تشخیص می‌دهند و پیام‌رسان، قاصدک و مگفا درخواستی برای پیدا کردن پیام دارند.

برای کد ورود، دو بار رسیدن پیام بهتر از نرسیدن آن است. می‌توانید ارسال تکراری را برای یک پیام، مانند خط آخر این نمونه، یا برای همه‌ی پیام‌ها با `PAYAMAK_ALLOW_DUPLICATES=true` مجاز کنید:

</div>

```go
payamak.To(mobile).Via(payamak.SMSIR).Send(ctx, text)                          // ابتدا با sms.ir
payamak.To(mobile).Failover(payamak.SMSIR, payamak.NikSMS).Send(ctx, text)     // سپس با این دو سرویس
payamak.To(mobile).Failover().Send(ctx, text)                                  // بدون جایگزین خودکار
payamak.To(mobile).AllowDuplicates(true).Template(ctx, "login", vars)          // ادامه، حتی بعد از پاسخ نرسیده
```

```rust
use laravel_payamak::to;

to(mobile).via("smsir").send(text).await?;                               // ابتدا با sms.ir
to(mobile).failover(["smsir", "niksms"]).send(text).await?;              // سپس با این دو سرویس
to(mobile).without_failover().send(text).await?;                         // بدون جایگزین خودکار
to(mobile).allow_duplicates(true).template("login", vars).await?;        // ادامه، حتی بعد از پاسخ نرسیده
```

```php
Payamak::to($mobile)->via('smsir')->send($text);                      // ابتدا با sms.ir
Payamak::to($mobile)->failover('smsir', 'niksms')->send($text);       // سپس با این دو سرویس
Payamak::to($mobile)->failover()->send($text);                        // بدون جایگزین خودکار
Payamak::to($mobile)->allowDuplicates()->template('login', $vars);    // ادامه، حتی بعد از پاسخ نرسیده
```

<div dir="rtl">

پترن فقط از سرویس‌هایی ارسال می‌شود که نسخه‌ای از آن را دارند، پس برای هر سرویس جایگزین هم یک نسخه تعریف کنید. برای هر سرویسی که خطا بدهد، یک هشدار با دلیل و [کد خطا](#codes-fa) در لاگ نوشته می‌شود، بدون شماره‌ی گیرنده.

<a name="errors-fa"></a>

## مدیریت خطاها

ارسال پیام به سه شکل ممکن است خطا بدهد و هر کدام واکنش متفاوتی لازم دارد:

- **نامعتبر:** شماره، متن یا پترن اشتباه است و درخواستی به هیچ سرویسی فرستاده نشده است.
- **ارسال‌نشده:** هیچ سرویسی پیام را ارسال نکرده است. دلیل هر سرویس در خطا آمده و تلاش دوباره بی‌خطر است. اگر `recipient` برابر true باشد، مشکل از شماره است.
- **نامشخص:** ممکن است سرویسی پیام را ارسال کرده باشد. اگر دوباره تلاش کنید، شاید پیام دو بار به گیرنده برسد.

</div>

```go
_, err := payamak.To(mobile).Send(ctx, text)
if _, ok := errors.AsType[*payamak.InvalidError](err); ok {
	// شماره، متن یا پترن اشتباه است. درخواستی به هیچ سرویسی فرستاده نشده است.
} else if failed, ok := errors.AsType[*payamak.FailedError](err); ok && failed.Recipient {
	// شماره وجود ندارد یا صاحب آن این نوع پیام را بسته است.
} else if ok {
	// هیچ سرویسی آن را ارسال نکرد. دلیل هر کدام در failed.Attempts است و تلاش دوباره بی‌خطر است.
} else if _, ok := errors.AsType[*payamak.UnconfirmedError](err); ok {
	// ممکن است سرویسی آن را ارسال کرده باشد. با تلاش دوباره شاید دو بار ارسال شود.
}
```

```rust
use laravel_payamak::Error;

match laravel_payamak::to(mobile).send(text).await {
    Ok(receipt) => println!("sent by {}", receipt.provider),
    // شماره، متن یا پترن اشتباه است. درخواستی به هیچ سرویسی فرستاده نشده است.
    Err(Error::Invalid(reason)) => println!("{reason}"),
    // شماره وجود ندارد یا صاحب آن این نوع پیام را بسته است.
    Err(Error::Failed { recipient: true, .. }) => println!("check the number"),
    // هیچ سرویسی آن را ارسال نکرد. هر تلاش یک دلیل دارد و تلاش دوباره بی‌خطر است.
    Err(Error::Failed { attempts, .. }) => println!("{attempts:?}"),
    // ممکن است سرویسی آن را ارسال کرده باشد. با تلاش دوباره شاید دو بار ارسال شود.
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
    // شماره، متن یا پترن اشتباه است. درخواستی به هیچ سرویسی فرستاده نشده است.
} catch (SendFailed $e) {
    // هیچ سرویسی آن را ارسال نکرد. دلیل هر کدام در $e->attempts است و تلاش دوباره بی‌خطر است.
    // اگر شماره وجود نداشته باشد یا صاحب آن این نوع پیام را بسته باشد، $e->recipient برابر true است.
} catch (SendUnconfirmed $e) {
    // ممکن است سرویسی آن را ارسال کرده باشد. با تلاش دوباره شاید دو بار ارسال شود.
}
```

<div dir="rtl">

هر درخواست حداکثر ۱۰ ثانیه طول می‌کشد و می‌توانید آن را با `PAYAMAK_TIMEOUT` تغییر دهید. با جایگزین خودکار، هر سرویس ۱۰ ثانیه‌ی جداگانه دارد. پیام‌هایی را که صفحه نباید منتظر آن‌ها بماند، در صف بگذارید.

<a name="codes-fa"></a>

### کدهای خطا

هر تلاش یک `reason` دارد که متن خود سرویس و برای خواندن انسان است. برای متن‌ها و هشدارهای خودتان از `failure` استفاده کنید:

| کد | معنی |
| --- | --- |
| `unreachable` | سرویس در دسترس نبود، یا اعلام کرد که قطع یا شلوغ است |
| `rate_limited` | تعداد درخواست‌ها یا پیام‌ها بیش از حد مجاز است |
| `no_credit` | اعتبار حساب کافی نیست |
| `invalid_key` | کلید، نام کاربری یا رمز اشتباه است |
| `template_missing` | سرویس این پترن را ندارد یا آن را تایید نکرده است |
| `refused` | مشکل از شماره است |
| `no_answer` | پاسخ نرسید یا خوانده نشد، پس ممکن است پیام ارسال شده باشد |
| `rejected` | دلیل دیگر، مانند خط فرستنده‌ی اشتباه. `reason` آن را مشخص می‌کند |

برای نمونه، می‌توانید حسابی را که اعتبار ندارد گزارش کنید:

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
    // مقدار attempt.failure.as_str() برابر "no_credit" است، مثلاً برای کلید فایل ترجمه.
}
```

```php
use Negahi\Payamak\Failure;

foreach ($e->attempts as $attempt) {
    if ($attempt->failure === Failure::NoCredit) {
        Log::error('Charge the account.', ['provider' => $attempt->provider]);
    }
    // مقدار $attempt->failure->value برابر "no_credit" است، مثلاً برای کلید فایل ترجمه.
}
```

<div dir="rtl">

این کدها بر اساس مستندات هر سرویس هستند. اگر سرویسی برای مشکلی مانند نداشتن اعتبار کد جداگانه‌ای نداشته باشد، `rejected` می‌گیرید.

وقتی پیام با جایگزین خودکار ارسال شود، خطایی نمی‌گیرید. ایونت [`MessageSent`](#events-fa) تلاش‌های ناموفق قبلی را دارد، بنابراین همچنان می‌توانید حساب بدون اعتبار را پیدا کنید.

<a name="notifications-fa"></a>

## نوتیفیکیشن و صف

پکیج کانال `payamak` را به نوتیفیکیشن‌های لاراول اضافه می‌کند تا بتوانید پیامک را از داخل صف ارسال کنید.

### شماره‌ی کاربر

ابتدا مشخص کنید که کانال، شماره‌ی کاربر را از کجا بخواند:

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

<a name="write-fa"></a>

### نوشتن نوتیفیکیشن

سپس در نوتیفیکیشن یک متن یا پترن برگردانید:

</div>

```go
// notifications/order_sent.go
type OrderSent struct {
	Number string
}

func (n OrderSent) Messages(ctx context.Context, user models.User) (notification.Messages, error) {
	return notification.Messages{Channels: []any{
		payamak.Message{Text: "سفارش " + n.Number + " ارسال شد."},
		// یا یک پترن: payamak.Message{Template: "order", Vars: payamak.Vars{"number": n.Number}}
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
        // یا یک پترن: Message::template("order", [("number", &self.number)])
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
        // یا یک پترن: Message::template('order', ['number' => $this->number])
        return Message::text("سفارش {$this->number} ارسال شد.");
    }
}
```

<div dir="rtl">

### ارسال نوتیفیکیشن

آن را مانند هر نوتیفیکیشن دیگری ارسال کنید:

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

### رفتار صف

- برای ارسال بدون صف، در Go از `notification.Send` و در Rust از `.send()` استفاده کنید. در PHP عبارت `ShouldQueue` را از کلاس بردارید.
- برای کاربری که شماره ندارد چیزی ارسال نمی‌شود.
- در PHP می‌توانید به شماره‌ای که کاربر ندارد هم ارسال کنید: `Notification::route('payamak', '09121234567')->notify(...)`.
- صف فقط بعد از خطایی که تکرارش بی‌خطر است دوباره تلاش می‌کند. وقتی پاسخ نرسیده باشد دوباره تلاش نمی‌کند، و PHP خطا را گزارش می‌کند و job را پایان می‌دهد.

<a name="fake-fa"></a>

## سرویس fake

مقدار پیش‌فرض `PAYAMAK_PROVIDER=fake` است. این سرویس چیزی ارسال نمی‌کند، هزینه‌ای ندارد و همه‌ی پیام‌ها را در لاگ می‌نویسد. هنگام توسعه، در برنامه‌ی خود کد ورود بخواهید و آن را در لاگ بخوانید.

برای خواندن پیام‌ها در یک صفحه، [جدول و صفحه](#stored-fa) را منتشر کنید.

می‌توانید سرویس fake را وادار به خطا کنید تا رفتار برنامه‌ی خود را ببینید:

</div>

```ini
# .env
PAYAMAK_FAKE_RESULT=failed        # هیچ سرویسی پیام را نفرستاد
PAYAMAK_FAKE_RESULT=unconfirmed   # پاسخ سرویس نرسید
```

<div dir="rtl">

<a name="tests-fa"></a>

## تست

### بررسی ارسال پیام

در تست، سرویس‌ها را با fake جایگزین کنید. هیچ درخواستی فرستاده نمی‌شود و می‌توانید بررسی کنید برنامه چه پیامی ارسال کرده است:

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

شماره یا پترن اشتباه، مانند محیط واقعی خطا می‌دهد. در Go پکیج `github.com/spirket/laravel-payamak/payamaktest` را import کنید.

### تست جایگزین خودکار

می‌توانید یک سرویس را وادار به خطا کنید تا ادامه‌ی کار برنامه را بررسی کنید:

| Go | Rust | PHP | نتیجه |
| --- | --- | --- | --- |
| `sms.Fail("kavenegar")` | `sms.fail_at("kavenegar")` | `$sms->fail('kavenegar')` | کاوه‌نگار پیام را رد می‌کند و نوبت سرویس بعدی می‌شود |
| `sms.FailWith(payamak.FailureNoCredit, "kavenegar")` | `sms.fail_at_with("kavenegar", Failure::NoCredit)` | `$sms->failWith(Failure::NoCredit, 'kavenegar')` | همان، با [کد یک خطا](#codes-fa) |
| `sms.Refuse("kavenegar")` | `sms.refuse_at("kavenegar")` | `$sms->refuse('kavenegar')` | کاوه‌نگار می‌گوید مشکل از شماره است |
| `sms.LoseAnswer("kavenegar")` | `sms.lose_answer_at("kavenegar")` | `$sms->loseAnswer('kavenegar')` | پاسخ کاوه‌نگار نمی‌رسد |
| `sms.Fail()` | `sms.fail()` | `$sms->fail()` | همه‌ی سرویس‌ها خطا می‌دهند. متدهای بالا هم بدون نام سرویس، روی همه اعمال می‌شوند |
| `sms.Work()` | `sms.work()` | `$sms->work()` | همه‌ی سرویس‌ها دوباره کار می‌کنند |

### بررسی پیام‌ها

| Go | Rust | PHP | نتیجه |
| --- | --- | --- | --- |
| `sms.Sent()` | `sms.sent()` | `$sms->sent()` | پیام‌ها، همراه با سرویس هر کدام |
| `sms.AssertNothingSent()` | `sms.assert_nothing_sent()` | `$sms->assertNothingSent()` | اگر پیامی ارسال شده باشد تست خطا می‌دهد |

<a name="own-fa"></a>

## سرویس دلخواه

اگر سرویس شما در پکیج نیست، می‌توانید آن را اضافه کنید. جایگزین خودکار، پترن و تست با آن هم کار می‌کنند.

### نوشتن سرویس

هر سرویس یک متد دارد که پیام را ارسال می‌کند و شناسه‌ی آن را برمی‌گرداند:

</div>

```go
// bootstrap/app.go
// داخل Options:
Packages: []laravel.Package{
	payamak.New(func(cfg *payamak.Config) {
		cfg.Providers = map[string]payamak.Provider{
			"mypanel": payamak.ProviderFunc(func(ctx context.Context, d payamak.Delivery) (string, error) {
				res, err := httpclient.JSON(map[string]string{"to": d.To, "text": d.Text}).Post(ctx, "https://sms.example.com/send")
				if err != nil {
					return "", err // ممکن است ارسال شده باشد.
				}
				if res.ClientError() {
					return "", payamak.Rejected(res.Text()) // ارسال نشده است، پس جایگزین خودکار ادامه می‌دهد.
				}

				return res.Text(), nil // شناسه‌ی پیام در سرویس.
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
        // علامت `?` مشخص می‌کند درخواست بدون پاسخ ممکن است ارسال شده باشد یا نه.
        let response = client::post("https://sms.example.com/send")
            .form([("to", &delivery.to), ("text", &delivery.text)])
            .send()
            .await?;
        if response.client_error() {
            // ارسال نشده است، پس جایگزین خودکار ادامه می‌دهد.
            return Err(ProviderError::Rejected(Failure::Rejected, response.text().into_owned()));
        }

        Ok(response.text().into_owned()) // شناسه‌ی پیام در سرویس.
    }
}
```

```rust
// src/app.rs
// داخل with_providers:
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
        // خطا در اینجا یعنی ممکن است پیام ارسال شده باشد.
        $response = Http::post('https://sms.example.com/send', ['to' => $delivery->to, 'text' => $delivery->text]);

        return $response->clientError()
            ? Result::rejected($response->body())  // ارسال نشده است، پس جایگزین خودکار ادامه می‌دهد.
            : Result::sent($response->body());     // شناسه‌ی پیام در سرویس.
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

مقداری که برمی‌گردانید ادامه‌ی کار را مشخص می‌کند:

- **شناسه:** پیام ارسال شده است.
- **رد شده (Rejected):** پیام ارسال نشده است و جایگزین خودکار ادامه می‌دهد. می‌توانید [کد خطا](#codes-fa) را هم اضافه کنید: در Go با `payamak.Rejected(reason, payamak.FailureNoCredit)`، در Rust با `ProviderError::Rejected(Failure::NoCredit, reason)` و در PHP با `Result::rejected($reason, Failure::NoCredit)`.
- **پذیرفته‌نشده (Refused):** مشکل از شماره است و جایگزین خودکار متوقف می‌شود. `payamak.Refused(...)`، `ProviderError::Refused(...)` یا `Result::refused(...)` را برگردانید.
- **هر خطای دیگر:** ممکن است پیام ارسال شده باشد، پس نتیجه نامشخص است.

### استفاده از سرویس

`PAYAMAK_PROVIDER=mypanel` را تنظیم کنید یا نام آن را به `PAYAMAK_FAILOVER` اضافه کنید. برای پترن، مقدار `text` در delivery خالی است و نام پترن و مقدارهای آن در delivery قرار دارند.

### پشتیبانی از تماس صوتی

برای پشتیبانی از [تماس صوتی](#calls-fa)، در Go متد `Call` را اضافه کنید (`payamak.Caller`) و در PHP اینترفیس `Negahi\Payamak\Contracts\Caller` را پیاده‌سازی کنید. در Rust مقدار `const CALLS: bool = true` را تنظیم کنید و در `send` مقدار `delivery.voice` را بررسی کنید. بدون این کار، تماس‌ها از سرویس شما عبور می‌کنند.

<a name="events-fa"></a>

## ایونت‌ها

پکیج بعد از هر پیام یک ایونت منتشر می‌کند تا بتوانید آن را ثبت کنید یا به کسی اطلاع دهید:

- **`MessageSent`** شماره، پیام، رسید و تلاش‌های ناموفق قبل از آن را دارد.
- **`MessageFailed`** شماره، پیام و خطا را دارد.
- **`CreditLow`** هنگام [کمبود اعتبار حساب](#low-credit-fa) منتشر می‌شود.

برای نمونه، این listener هر خطا را در لاگ می‌نویسد:

</div>

```go
// listeners/log_failed_message.go
func LogFailedMessage(ctx context.Context, e payamak.MessageFailed) error {
	slog.ErrorContext(ctx, "A text message failed.", "error", e.Err)

	return nil
}

// سپس آن را به All در listeners/listeners.go اضافه کنید:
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
    // لاراول ۱۱ به بعد آن را خودش پیدا می‌کند. در لاراول ۱۰ آن را در EventServiceProvider ثبت کنید.
    public function handle(MessageFailed $event): void
    {
        Log::error('A text message failed.', ['error' => $event->exception->getMessage()]);
    }
}
```

<div dir="rtl">

اگر listener خطا بدهد، خطای آن گزارش می‌شود و روی پیام اثری ندارد.

<a name="stored-fa"></a>

## ذخیره‌ی پیام‌ها

پکیج می‌تواند همه‌ی پیام‌ها را در یک جدول نگه دارد؛ برای گزارش‌گیری یا برای صفحه‌ای که پیام‌ها را هنگام توسعه نشان می‌دهد. این امکان به صورت پیش‌فرض خاموش است و فایل‌هایی را که لازم دارید خودتان منتشر می‌کنید.

### انتشار فایل‌ها

| | PHP | Go و Rust |
| --- | --- | --- |
| **مایگریشن‌ها** | `php artisan vendor:publish --tag=payamak-migrations` | `laravel payamak:publish migrations` |
| **صفحه** | `php artisan vendor:publish --tag=payamak-views` | `laravel payamak:publish views` |
| **تنظیمات** | `php artisan vendor:publish --tag=payamak-config` | در کد |

این دستورها فایل‌ها را در برنامه‌ی شما کپی می‌کنند و بعد از آن می‌توانید تغییرشان دهید. فایلی که از قبل وجود داشته باشد تغییر نمی‌کند.

### نگه داشتن پیام‌ها

1. مایگریشن‌ها را منتشر کنید و `migrate` را اجرا کنید.
2. در `.env` مقدار `PAYAMAK_STORE=true` را تنظیم کنید.

جدول این ستون‌ها را دارد:

| ستون | محتوا |
| --- | --- |
| `to` | شماره |
| `text`، `template`، `vars` | محتوای ارسال‌شده |
| `voice` | آیا تماس صوتی بوده است |
| `status` | `sent`، `failed` یا `unconfirmed`. مقدار `sent` یعنی سرویس پیام را پذیرفته است |
| `provider`، `provider_id` | سرویسی که پیام را فرستاد و شماره‌ی پیام در آن |
| `error` | دلیل خطا |
| `created_at` | زمان، به وقت UTC |

> [!WARNING]
> این جدول شماره‌ی کاربران و کدهای ورود را در خود دارد. ردیف‌های قدیمی را به صورت زمان‌بندی‌شده پاک کنید.

برای نمونه، این کد ردیف‌های قدیمی‌تر از ۹۰ روز را پاک می‌کند. هر ساعت اجرا می‌شود، بنابراین هر بار فقط چند ردیف برای پاک کردن وجود دارد:

</div>

```go
// در laravel.Options فایل main.go. به "go.laravel.com/schedule" و "go.laravel.com/db" نیاز دارد.
Schedule: func(_ context.Context, s *schedule.Schedule) {
	s.Call("delete-old-messages", func(ctx context.Context) error {
		_, err := db.Table("payamak_messages").Where("created_at", "<", time.Now().UTC().AddDate(0, 0, -90)).Delete(ctx)

		return err
	}).Hourly()
},
```

```rust
use laravel::db::{self, col};
use laravel::time::ToSpan;

// در ApplicationBuilder برنامه‌ی خودتان:
.with_schedule(|schedule, _| {
    schedule.call(|| async {
        let old = (laravel::now() - 90.days()).timestamp();
        db::table("payamak_messages").filter(col("created_at").lt(old)).delete().await?;

        laravel::Result::Ok(())
    }).hourly();
})
```

```php
// routes/console.php
Schedule::call(fn () => DB::table('payamak_messages')->where('created_at', '<', now('UTC')->subDays(90))->delete())->hourly();
```

<div dir="rtl">

ستون `created_at` ایندکس دارد، پس این کار در جدول بزرگ هم سریع می‌ماند. اگر جدول از قبل میلیون‌ها ردیف قدیمی دارد، ابتدا آن‌ها را بخش‌بخش پاک کنید، مثلاً هر بار یک ماه.

اگر پیام‌ها را با `provider_id` پیدا می‌کنید، مثلاً برای ذخیره‌ی گزارش تحویل، در یک مایگریشن از برنامه‌ی خودتان برای این ستون ایندکس بسازید.

<a name="json-fa"></a>

### پیام‌ها به صورت JSON

پکیج یک handler دارد که ۵۰ پیام آخر را برمی‌گرداند. پکیج مسیری برای آن اضافه نمی‌کند، پس آدرس را خودتان انتخاب کنید:

</div>

```go
// routes/web.go
if cfg.App.Env == config.Local {
	route.Get("/payamak", payamak.Inbox)
}
```

```rust
// src/app.rs
// داخل with_routing(|routing, config| ...):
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

پاسخ به این شکل است:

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

> [!WARNING]
> پیام‌ها ممکن است کد ورود داشته باشند. این مسیر را مانند نمونه فقط در محیط local اضافه کنید، یا آن را پشت ورودی بگذارید که فقط تیم شما به آن دسترسی دارد.

### صفحه‌ی پیام‌ها

می‌توانید صفحه‌ای را منتشر کنید که این پیام‌ها را نشان می‌دهد و خودش به‌روز می‌شود. مسیر آن را کنار مسیر بالا اضافه کنید. صفحه، پیام‌ها را از `/payamak` می‌خواند که در فایل منتشرشده یک مقدار ثابت است:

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

این متغیرها را در `.env` تنظیم کنید:

| متغیر | پیش‌فرض | کاربرد |
| --- | --- | --- |
| `PAYAMAK_PROVIDER` | `fake` | سرویس اول |
| `PAYAMAK_FAILOVER` | خالی | سرویس‌های بعدی، جداشده با ویرگول انگلیسی. اگر خالی باشد، جایگزین خودکار خاموش است |
| `PAYAMAK_ALLOW_DUPLICATES` | `false` | ادامه‌ی کار بعد از پاسخ نرسیده، حتی اگر پیام دو بار برسد |
| `PAYAMAK_TIMEOUT` | `10` | بیشترین زمان یک درخواست، به ثانیه |
| `PAYAMAK_FAKE_RESULT` | `sent` | پاسخ سرویس fake: `sent`، `failed` یا `unconfirmed` |
| `PAYAMAK_LOW_CREDIT_LOG` | `true` | وقتی [اعتبار کم شد](#low-credit-fa) هشدار در لاگ نوشته می‌شود |
| `PAYAMAK_LOW_CREDIT_NUMBERS` | خالی | شماره‌هایی که برای آن پیامک می‌گیرند، با ویرگول انگلیسی |
| `PAYAMAK_STORE` | `false` | پیام‌ها را در [جدولی که منتشر کرده‌اید](#stored-fa) نگه می‌دارد |

متغیرهای هر سرویس در بخش [سرویس‌ها](#variables-fa) آمده است. هر سرویس می‌تواند `<PROVIDER>_LOW_CREDIT` هم داشته باشد، مانند `KAVENEGAR_LOW_CREDIT`.

تنظیمات را در کد هم می‌توانید تغییر دهید: در Go داخل `payamak.New(func(cfg *payamak.Config) { ... })`، در Rust در بخش `PayamakConfig` و در PHP در `config/payamak.php`.

پکیج تنظیمات را برای هر پیام دوباره می‌خواند. [حساب‌های دیتابیس](#accounts-fa) نسبت به این متغیرها اولویت دارند.

<a name="before-live"></a>

## آماده‌سازی برای محیط واقعی

پیش از ارسال پیام به کاربران واقعی:

1. سرویس واقعی را تنظیم کنید و یک متن و همه‌ی پترن‌ها را به گوشی خودتان ارسال کنید.
2. همین کار را با `Via`، `via` یا `->via()` برای هر سرویس جایگزین انجام دهید. اگر از تماس صوتی استفاده می‌کنید، آن را هم با هر سرویس امتحان کنید.
3. [هشدار کمبود اعتبار](#low-credit-fa) را روشن کنید.
4. تعداد درخواست کد ورود را مطابق بخش زیر محدود کنید.

اگر سرویسی پاسخی بدهد که پکیج نتواند بخواند، نتیجه‌ی پیام «نامشخص» است. لطفاً آن پاسخ را بدون کلیدتان در [issueهای پروژه](https://github.com/spirket/laravel-payamak/issues) گزارش کنید.

<a name="limit-fa"></a>

### محدود کردن درخواست کد ورود

هر کسی می‌تواند با درخواست کد برای شماره‌های زیاد، اعتبار حساب شما را خالی کند. پکیج فقط شماره را می‌بیند، بنابراین محدودیت را باید برنامه‌ی شما با rate limiter لاراول اعمال کند:

</div>

```go
// در handlerای که کد را ارسال می‌کند:
if _, err := rate.Attempt(r, "code:ip:"+r.IPNetwork(), rate.PerHour(30)); err != nil {
	return web.Fail(err)
}
if _, err := rate.Attempt(r, "code:mobile:"+mobile, rate.PerHour(5)); err != nil {
	return web.Fail(err)
}
_, err := payamak.To(mobile).Template(r, "login", payamak.Vars{"code": code})
```

```rust
// در handlerای که کد را ارسال می‌کند:
use laravel::rate_limit::{self, Limit};

rate_limit::attempt(&format!("code:ip:{}", request.ip_network()), Limit::per_hour(30)).await??;
rate_limit::attempt(&format!("code:mobile:{mobile}"), Limit::per_hour(5)).await??;
laravel_payamak::to(mobile).template("login", [("code", code)]).await?;
```

```php
// در کنترلری که کد را ارسال می‌کند:
use Illuminate\Support\Facades\RateLimiter;

abort_unless(RateLimiter::attempt('code:ip:'.$request->ip(), 30, fn () => true, 3600), 429);
abort_unless(RateLimiter::attempt("code:mobile:$mobile", 5, fn () => true, 3600), 429);
Payamak::to($mobile)->template('login', ['code' => $code]);
```

<div dir="rtl">

- محدودیت اول برای کسی است که درخواست می‌دهد و محدودیت دوم از صاحب شماره محافظت می‌کند. عددهای 30 و 5 را متناسب با برنامه‌ی خود تغییر دهید. در اینترنت موبایل، افراد زیادی یک IP مشترک دارند، پس محدودیت اول را خیلی کم نگذارید.
- پیش از بررسی محدودیت، شماره را به شکل `09121234567` تبدیل کنید. در غیر این صورت، هر شکل نوشتن شماره جداگانه شمرده می‌شود.
- اگر برنامه پشت load balancer یا CDN است، trusted proxyهای لاراول را تنظیم کنید. در غیر این صورت، IP همه‌ی کاربران یکسان دیده می‌شود.

<a name="migrate-fa"></a>

## مهاجرت از kavenegar/laravel

اگر برنامه‌ی شما پیامک را با `kavenegar/laravel` می‌فرستد، حساب کاوه‌نگار، خط و پترن‌های پنل شما همان می‌ماند و فقط کد تغییر می‌کند. هر دو پکیج هم‌زمان نصب می‌شوند، پس می‌توانید پیام‌ها را یکی‌یکی منتقل کنید.

### انتقال کلید

این پکیج را نصب کنید و کلید را از `config/kavenegar.php` به `.env` ببرید. خط فرستنده که پیش‌تر در هر فراخوانی می‌نوشتید، حالا یک تنظیم است:

</div>

```ini
PAYAMAK_PROVIDER=kavenegar
KAVENEGAR_API_KEY=your-key
KAVENEGAR_SENDER=2000500666
```

<div dir="rtl">

### تغییر کد ارسال

</div>

```php
// قبل
use Kavenegar\Exceptions\ApiException;
use Kavenegar\Exceptions\HttpException;

try {
    $result = Kavenegar::Send('2000500666', '09121234567', 'سفارش شما ارسال شد.');
    $id = $result[0]->messageid;
} catch (ApiException|HttpException $e) {
    report($e);
}
```

```php
// بعد
use Negahi\Payamak\Exceptions\SendFailed;
use Negahi\Payamak\Exceptions\SendUnconfirmed;
use Negahi\Payamak\Facades\Payamak;

try {
    $receipt = Payamak::to('09121234567')->send('سفارش شما ارسال شد.');
    $id = $receipt->id;
} catch (SendFailed $e) {
    report($e); // ارسال نشده است و تلاش دوباره خطری ندارد.
} catch (SendUnconfirmed $e) {
    report($e); // شاید ارسال شده باشد و با تلاش دوباره، پیام دو بار برسد.
}
```

<div dir="rtl">

به جای آرایه‌ای از شماره‌ها از [`sendEach`](#many-fa) استفاده کنید که برای هر شماره یک نتیجه برمی‌گرداند. این پکیج فقط به شماره‌های موبایل ایران پیام می‌فرستد.

### تغییر پترن‌ها

پترن‌های کاوه‌نگار در پنل آن می‌مانند. در `config/payamak.php` برای هر کدام یک نام دلخواه بگذارید و توکن هر مقدار را مشخص کنید. اگر این فایل را ندارید، `php artisan vendor:publish --tag=payamak-config` را اجرا کنید:

</div>

```php
// config/payamak.php
'templates' => [
    'login' => [
        'kavenegar' => ['id' => 'login-code', 'params' => ['token=code']],
    ],
    'order' => [
        'kavenegar' => ['id' => 'order-sent', 'params' => ['token=number', 'token10=name']],
    ],
],
```

```php
// قبل
Kavenegar::VerifyLookup($mobile, '4821', null, null, 'login-code');

// بعد
Payamak::to($mobile)->template('login', ['code' => 4821]);
```

<div dir="rtl">

اگر نوع پیام را `call` گذاشته بودید، به جای `template` از [`callTemplate`](#calls-fa) استفاده کنید.

### تغییر نوتیفیکیشن‌ها

| `kavenegar/laravel` | این پکیج |
| --- | --- |
| نوتیفیکیشنی که از `KavenegarBaseNotification` ارث می‌برد | نوتیفیکیشن معمولی لاراول با `['payamak']` در `via` |
| `toKavenegar()` | `toPayamak()` |
| `(new KavenegarMessage('...'))` | `Message::text('...')` |
| `->verifyLookup('order-sent', [...])` | `Message::template('order', [...])` |
| `routeNotificationForKavenegar()` | `routeNotificationForPayamak()` |

نمونه‌ی کامل در بخش [نوتیفیکیشن و صف](#notifications-fa) آمده است.

### پس از انتقال

وقتی دیگر هیچ کدی از پکیج قبلی استفاده نمی‌کند، `composer remove kavenegar/laravel` را اجرا کنید. پس از آن این امکانات بدون تغییر در کد ارسال در دسترس شما هستند:

- یک سرویس دوم به [جایگزین خودکار](#failover-fa) اضافه کنید تا اگر کاوه‌نگار پیامی را رد کرد، از طریق آن ارسال شود.
- در تست‌ها از [سرویس fake](#tests-fa) استفاده کنید تا هیچ پیامی ارسال نشود.

<a name="upgrade-fa"></a>

## به‌روزرسانی

همه‌ی تغییرات در [CHANGELOG](https://github.com/spirket/laravel-payamak/blob/main/CHANGELOG.md) آمده است. نسخه‌های زیر به تغییر در برنامه‌ی شما نیاز دارند:

### به‌روزرسانی به 0.5

- **پیام‌های ذخیره‌شده:** مایگریشن‌ها را منتشر و `PAYAMAK_STORE=true` را تنظیم کنید، چون پکیج دیگر جدول را نمی‌سازد. نام فایل‌ها را تغییر ندهید تا دیتابیسی که آن‌ها را قبلاً اجرا کرده است دوباره اجرایشان نکند.
- **صفحه‌ی پیام‌ها:** صفحه را منتشر کنید و [دو مسیر آن](#json-fa) را اضافه کنید. متغیر `PAYAMAK_INBOX` دیگر وجود ندارد.
- **اعتبار به ریال:** اعتبار فراز اس‌ام‌اس حالا به ریال است، پس `FARAZSMS_LOW_CREDIT` را در ده ضرب کنید. نوع مقدار اعتبار در Go برابر `int64`، در Rust برابر `i64` و در PHP برابر `int` است.
- **Rust:** در `ProviderError::Rejected` یک `Failure` قبل از متن آمده، `credits()` یک `Result` برمی‌گرداند و `PayamakConfig::store` از نوع `bool` است. `Account`، `Attempt`، `Error::Request` و `MessageSent` فیلدهای جدید دارند.

### به‌روزرسانی به 0.4

- **PHP:** اگر `config/payamak.php` را منتشر کرده‌اید، خط‌های `low_credit` را از فایل پکیج به حساب‌های خود اضافه کنید.
- **نیک اس‌ام‌اس:** اگر `URL` را خودتان تنظیم کرده‌اید، `/api/v2` را از آن حذف کنید.
- **Rust:** `Account` و `PayamakConfig` فیلدهای جدید دارند.

<a name="notes-fa"></a>

## نکته‌های امنیتی

- کلیدها و شماره‌ی گیرنده در خطاها و لاگ پکیج نمی‌آیند. تنها استثنا سرویس `fake` است که پیام را در لاگ می‌نویسد.
- بعضی سرویس‌ها کلید را در محل نامعمولی دریافت می‌کنند. کاوه‌نگار کلید را در آدرس (URL) می‌گیرد و نجوا کلید و متن پیام را. ملی‌پیامک، فراپیامک، نیک اس‌ام‌اس، آسانک و پیام‌رسان کلید را در بدنه‌ی درخواست می‌گیرند. اگر پروکسی شما درخواست‌های خروجی را ثبت می‌کند، این آدرس‌ها را مستثنا کنید.
- برای گزارش آسیب‌پذیری، [SECURITY.md](https://github.com/spirket/laravel-payamak/blob/main/SECURITY.md) را ببینید.

## مجوز

یکی از پکیج‌های [اسپرکت](https://spirket.github.io/fa/)، ساخته‌ی [مرتضی نگهی](https://github.com/m-negahi). [MIT](LICENSE).

</div>
