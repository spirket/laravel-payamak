# تنظیمات Laravel Payamak

متغیرهای محیطی و مقادیر پیش‌فرض Laravel Payamak برای تنظیم سرویس پیامک، الگوها و ارسال را ببینید.

این متغیرها را در `.env` تنظیم کنید:

| متغیر | پیش‌فرض | کاربرد |
| --- | --- | --- |
| `PAYAMAK_PROVIDER` | `fake` | سرویس اول |
| `PAYAMAK_FAILOVER` | خالی | سرویس‌های بعدی، جداشده با ویرگول انگلیسی. اگر خالی باشد، جایگزین خودکار خاموش است |
| `PAYAMAK_ALLOW_DUPLICATES` | `false` | ادامه‌ی کار بعد از پاسخ نرسیده، حتی اگر پیام دو بار برسد |
| `PAYAMAK_TIMEOUT` | `10` | بیشترین زمان یک درخواست، به ثانیه |
| `PAYAMAK_FAKE_RESULT` | `sent` | پاسخ سرویس fake: `sent`، `failed` یا `unconfirmed` |
| `PAYAMAK_LOW_CREDIT_LOG` | `true` | وقتی [اعتبار کم شد](../reports/#alert) هشدار در لاگ نوشته می‌شود |
| `PAYAMAK_LOW_CREDIT_NUMBERS` | خالی | شماره‌هایی که برای آن پیامک می‌گیرند، با ویرگول انگلیسی |
| `PAYAMAK_STORE` | `false` | پیام‌ها را در [جدولی که منتشر کرده‌اید](../stored/index.md) نگه می‌دارد |

متغیرهای هر سرویس در بخش [سرویس‌ها](../providers/#variables) آمده است. هر سرویس می‌تواند `<PROVIDER>_LOW_CREDIT` هم داشته باشد، مانند `KAVENEGAR_LOW_CREDIT`.

تنظیمات را در کد هم می‌توانید تغییر دهید: در Go داخل `payamak.New(func(cfg *payamak.Config) { ... })`، در Rust در بخش `PayamakConfig` و در PHP در `config/payamak.php`.

پکیج تنظیمات را برای هر پیام دوباره می‌خواند. [حساب‌های دیتابیس](../accounts/index.md) نسبت به این متغیرها اولویت دارند.

