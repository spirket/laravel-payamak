# تنظیمات Laravel Payamak

همه‌ی متغیرهای پکیج و مقدار پیش‌فرض هر کدام.

| متغیر | پیش‌فرض | |
| --- | --- | --- |
| `PAYAMAK_PROVIDER` | `fake` | سرویس اول |
| `PAYAMAK_FAILOVER` | خالی | سرویس‌های بعدی، با ویرگول انگلیسی. خالی یعنی خاموش |
| `PAYAMAK_ALLOW_DUPLICATES` | `false` | بعد از پاسخِ نرسیده هم ادامه بده، حتی اگر پیام دو بار برسد |
| `PAYAMAK_TIMEOUT` | `10` | بیشترین زمان یک درخواست، به ثانیه |
| `PAYAMAK_FAKE_RESULT` | `sent` | پاسخ سرویس fake: `sent`، `failed` یا `unconfirmed` |
| `PAYAMAK_LOW_CREDIT_LOG` | `true` | وقتی [اعتبار کم شد](../reports/#alert) در لاگ هشدار بنویس |
| `PAYAMAK_LOW_CREDIT_NUMBERS` | خالی | شماره‌هایی که برای آن پیامک می‌گیرند، با ویرگول انگلیسی |
| `PAYAMAK_STORE` | `false` | پیام‌ها را در [جدولی که منتشر کرده‌اید](../stored/index.md) نگه دار |

متغیرهای هر سرویس در بخش [سرویس‌ها](../providers/index.md) است و هر کدام می‌تواند `<PROVIDER>_LOW_CREDIT` هم داشته باشد، مثل `KAVENEGAR_LOW_CREDIT`. در کد، تنظیمات در Go داخل `payamak.New(func(cfg *payamak.Config) { ... })`، در Rust در بخش `PayamakConfig` و در PHP در `config/payamak.php` است.

پکیج تنظیمات را برای هر پیام دوباره می‌خواند، و [حساب‌های پایگاه داده‌ی شما](../accounts/index.md) بر این‌ها مقدم‌اند.

