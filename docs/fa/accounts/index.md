# نگه داشتن حساب سرویس‌های پیامک در پایگاه داده

سرویس‌ها و کلیدهایشان را از جدول خودتان بخوانید تا هر تغییر همان لحظه کار کند.

اگر حساب‌ها در یک جدول باشند، مدیر سایت سرویس، کلید یا ترتیب جایگزین‌ها را در پنل عوض می‌کند و نسخه‌ی جدید لازم نیست. تابعی به پکیج بدهید که آن‌ها را بخواند. پکیج برای هر پیام و هر سؤال یک بار تابع شما را صدا می‌زند و پاسخ را هیچ‌وقت نگه نمی‌دارد. پس تغییر از همان پیام بعدی کار می‌کند، حتی با Octane و در پردازش صفی که از قبل روشن است. اگر تابع چیزی پیدا نکند، تنظیمات به کار می‌رود.

## ساختن جدول

پکیج این جدول را نمی‌سازد و شما تصمیم می‌گیرید حساب‌ها کجا بمانند. برای نمونه، یک migration برای جدولی به اسم `sms_accounts` بسازید:

| ستون | نوع | نمونه |
| --- | --- | --- |
| `position` | عدد صحیح | `1`. اولین حسابی که روشن است پیام را می‌فرستد و بعدی‌ها به ترتیب جایگزین آن هستند |
| `provider` | رشته، یکتا | `kavenegar`، یکی از اسم‌های [سرویس‌ها](../providers/index.md) یا [سرویس خودتان](../custom/index.md) |
| `username` | رشته، پیش‌فرض خالی | برای سرویس‌هایی که لازم دارند |
| `key` | متن | کلید API یا رمز، رمزنگاری‌شده |
| `sender` | رشته، پیش‌فرض خالی | `2000500666` |
| `low_credit` | عدد صحیح، پیش‌فرض ۰ | `500000` برای [هشدار](../reports/#alert). صفر یعنی بدون هشدار |
| `disabled` | بولی، پیش‌فرض false | حساب را خاموش می‌کند |

کلیدها را مثل نمونه‌ی زیر رمزنگاری‌شده نگه دارید تا کسی با یک نسخه از پایگاه داده نتواند از حساب شما پیام بفرستد.

## خواندن حساب‌ها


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


## این حساب‌ها چه چیزی را عوض می‌کنند

- جای `PAYAMAK_PROVIDER`، `PAYAMAK_FAILOVER` و متغیرهای هر سرویس را می‌گیرند. بقیه‌ی تنظیمات، مثل زمان انتظار، سر جایشان می‌مانند.
- **از حساب خاموش** رد می‌شویم، حتی اگر کد شما با `via` اسمش را آورده باشد. اولین حساب روشن جایش را می‌گیرد. باز هم می‌توانید وضعیت پیام‌هایی را که با آن فرستاده‌اید بپرسید.
- **اشتباه**، مثلاً حسابی که کلید ندارد، هنگام ارسال خطا می‌دهد، نه هنگام بالا آمدن برنامه. پس بگذارید مدیر بعد از هر تغییر یک پیام آزمایشی بفرستد.
- **اگر پایگاه داده قطع باشد** همان خطا را می‌گیرید و چیزی ارسال نمی‌شود. پکیج بی‌خبر سراغ تنظیمات نمی‌رود.
- تابع برای هر پیام اجرا می‌شود. اگر پاسخش را در کش می‌گذارید، وقتی مدیر حسابی را ذخیره می‌کند کلیدش را پاک کنید و کشی داشته باشید که بین همه‌ی پردازش‌ها مشترک باشد.
- بررسی ساعتی اعتبار همیشه در زمان‌بند هست و فقط از حساب‌هایی می‌پرسد که `low_credit` دارند.
- `url` هم هست، برای [محیط آزمایشی](../providers/#sandbox).

