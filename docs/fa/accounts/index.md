# نگه داشتن حساب سرویس‌های پیامک در دیتابیس

سرویس‌ها و کلیدهایشان را از جدول خودتان بخوانید تا هر تغییر از پیام بعدی اعمال شود.

می‌توانید حساب سرویس‌ها را در جدولی از دیتابیس خودتان نگه دارید تا مدیر سایت، سرویس، کلید یا ترتیب جایگزین‌ها را از پنل تغییر دهد. پکیج برای هر پیام یا هر پرسش، یک بار تابع شما را صدا می‌زند و نتیجه را نگه نمی‌دارد. به همین دلیل هر تغییر از پیام بعدی اعمال می‌شود، حتی با Octane یا در queue workerای که از قبل در حال اجراست. اگر تابع چیزی برنگرداند، پکیج از تنظیمات استفاده می‌کند.

## ساخت جدول

پکیج این جدول را نمی‌سازد. برای نمونه، می‌توانید یک مایگریشن برای جدولی با نام `sms_accounts` بنویسید:

| ستون | نوع | مثال |
| --- | --- | --- |
| `position` | عدد صحیح | `1`. اولین حساب فعال پیام را ارسال می‌کند و حساب‌های بعدی به ترتیب جایگزین آن هستند |
| `provider` | رشته، یکتا | `kavenegar`، یکی از نام‌های [سرویس‌ها](../providers/index.md) یا [سرویس خودتان](../custom/index.md) |
| `username` | رشته، پیش‌فرض خالی | برای سرویس‌هایی که لازم دارند |
| `key` | متن | کلید API یا رمز، رمزنگاری‌شده |
| `sender` | رشته، پیش‌فرض خالی | `2000500666` |
| `low_credit` | عدد صحیح، پیش‌فرض ۰ | `500000` برای [هشدار](../reports/#alert). مقدار صفر یعنی بدون هشدار |
| `disabled` | بولی، پیش‌فرض false | حساب را غیرفعال می‌کند |

> [!WARNING]
> کلیدها را مانند نمونه‌ی زیر رمزنگاری‌شده نگه دارید. در غیر این صورت، هر کسی که نسخه‌ای از دیتابیس شما داشته باشد می‌تواند از حساب شما پیام ارسال کند.

## خواندن حساب‌ها

تابعی به پکیج بدهید که حساب‌ها را به ترتیب برگرداند:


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


## رفتار حساب‌های ذخیره‌شده

- این حساب‌ها جایگزین `PAYAMAK_PROVIDER`، `PAYAMAK_FAILOVER` و متغیرهای هر سرویس می‌شوند. بقیه‌ی تنظیمات، مانند زمان انتظار، همچنان اعمال می‌شوند.
- از حساب غیرفعال استفاده نمی‌شود، حتی اگر کد شما با `via` نام آن را آورده باشد. اولین حساب فعال جای آن را می‌گیرد. وضعیت پیام‌هایی را که قبلاً با آن ارسال شده‌اند همچنان می‌توانید بپرسید.
- اشتباه در حساب، مانند نداشتن کلید، هنگام ارسال خطا می‌دهد و نه هنگام اجرای برنامه. امکانی فراهم کنید که مدیر بعد از هر تغییر یک پیام آزمایشی ارسال کند.
- اگر دیتابیس در دسترس نباشد، خطای آن را می‌گیرید و چیزی ارسال نمی‌شود. پکیج در این حالت از تنظیمات استفاده نمی‌کند.
- اگر نتیجه‌ی تابع را در کش می‌گذارید، هنگام ذخیره‌ی حساب کلید آن را پاک کنید و از کشی استفاده کنید که بین همه‌ی پردازش‌ها مشترک باشد.
- بررسی ساعتی اعتبار همیشه در زمان‌بند وجود دارد و فقط از حساب‌هایی می‌پرسد که `low_credit` دارند.
- برای استفاده از [محیط آزمایشی](../providers/#sandbox)، `url` را هم برگردانید.

