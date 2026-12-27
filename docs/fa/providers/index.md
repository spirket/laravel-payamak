# سرویس‌های پیامک ایرانی برای لاراول: کاوه‌نگار، sms.ir، ملی‌پیامک و ۱۳ سرویس دیگر

۱۶ سرویس پشتیبانی‌شده، متغیرهای مورد نیاز هر کدام و روش استفاده از محیط آزمایشی.

## متغیرهای هر سرویس

یکی از نام‌های این جدول را در `PAYAMAK_PROVIDER` بنویسید و متغیرهای همان سرویس را در `.env` تنظیم کنید:

| نام | متغیرها | پترن |
| --- | --- | --- |
| `kavenegar` | `KAVENEGAR_API_KEY`، `KAVENEGAR_SENDER` (اختیاری) | با نام، تا پنج مقدار |
| `smsir` | `SMSIR_API_KEY`، `SMSIR_SENDER` | با شماره |
| `melipayamak` | `MELIPAYAMAK_USERNAME`، `MELIPAYAMAK_API_KEY`، `MELIPAYAMAK_SENDER` | با شماره (`bodyId`) |
| `farapayamak` | `FARAPAYAMAK_USERNAME`، `FARAPAYAMAK_API_KEY`، `FARAPAYAMAK_SENDER` | با شماره (`bodyId`) |
| `farazsms` | `FARAZSMS_API_KEY`، `FARAZSMS_SENDER` | با کد |
| `payamresan` | `PAYAMRESAN_API_KEY`، `PAYAMRESAN_SENDER` | با کلید |
| `niksms` | `NIKSMS_USERNAME`، `NIKSMS_PASSWORD`، `NIKSMS_SENDER` | ندارد، از [متن](../templates/index.md) استفاده کنید |
| `ghasedak` | `GHASEDAK_API_KEY`، `GHASEDAK_SENDER` (اختیاری) | با نام |
| `magfa` | `MAGFA_USERNAME` (به شکل `username/domain`)، `MAGFA_PASSWORD`، `MAGFA_SENDER` | ندارد، از [متن](../templates/index.md) استفاده کنید |
| `ippanel` | `IPPANEL_API_KEY`، `IPPANEL_SENDER` (مثل `+983000505`) | با کد |
| `asanak` | `ASANAK_USERNAME`، `ASANAK_PASSWORD`، `ASANAK_SENDER` | با شماره |
| `amoot` | `AMOOT_API_KEY`، `AMOOT_SENDER` (برای خط عمومی `public`) | با شماره |
| `msgway` | `MSGWAY_API_KEY` | با شماره. فقط پترن می‌فرستد و متن عادی ندارد |
| `najva` | `NAJVA_API_KEY`، `NAJVA_SENDER` (برای متن اختیاری) | با نام، تا پنج مقدار |
| `mediana` | `MEDIANA_API_KEY`، `MEDIANA_SENDER` (اختیاری) | با کد |
| `raygansms` | `RAYGANSMS_USERNAME`، `RAYGANSMS_PASSWORD`، `RAYGANSMS_SENDER` | ندارد، از [متن](../templates/index.md) استفاده کنید |
| `fake` | ندارد | هر پترنی |

اگر سرویس انتخاب‌شده کلید نداشته باشد، برنامه در Go و Rust اجرا نمی‌شود. در PHP هنگام ارسال خطا می‌گیرید.

## خط فرستنده

فرستنده (`SENDER`) شماره‌ی خط شماست. اگر برنامه‌ی شما فقط پترن ارسال می‌کند، به آن نیاز ندارید؛ به‌جز در فراز اس‌ام‌اس، آی‌پی‌پنل و نجوا. در نجوا باید آدرس IP سرور را هم در پنل ثبت کنید.

## استفاده از محیط آزمایشی

بعضی سرویس‌ها یک محیط آزمایشی (sandbox) با آدرس جداگانه دارند. برای استفاده از آن، آدرس همان حساب را تغییر دهید:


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


