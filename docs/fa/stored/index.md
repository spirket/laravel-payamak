# ذخیره‌ی پیامک‌های ارسالی در دیتابیس

سابقه‌ی پیام‌ها را در یک جدول نگه دارید و آن را به صورت JSON یا در یک صفحه بخوانید.

پکیج می‌تواند همه‌ی پیام‌ها را در یک جدول نگه دارد؛ برای گزارش‌گیری یا برای صفحه‌ای که پیام‌ها را هنگام توسعه نشان می‌دهد. این امکان به صورت پیش‌فرض خاموش است و فایل‌هایی را که لازم دارید خودتان منتشر می‌کنید.

## انتشار فایل‌ها

| | PHP | Go و Rust |
| --- | --- | --- |
| **مایگریشن‌ها** | `php artisan vendor:publish --tag=payamak-migrations` | `laravel payamak:publish migrations` |
| **صفحه** | `php artisan vendor:publish --tag=payamak-views` | `laravel payamak:publish views` |
| **تنظیمات** | `php artisan vendor:publish --tag=payamak-config` | در کد |

این دستورها فایل‌ها را در برنامه‌ی شما کپی می‌کنند و بعد از آن می‌توانید تغییرشان دهید. فایلی که از قبل وجود داشته باشد تغییر نمی‌کند.

## نگه داشتن پیام‌ها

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


ستون `created_at` ایندکس دارد، پس این کار در جدول بزرگ هم سریع می‌ماند. اگر جدول از قبل میلیون‌ها ردیف قدیمی دارد، ابتدا آن‌ها را بخش‌بخش پاک کنید، مثلاً هر بار یک ماه.

اگر پیام‌ها را با `provider_id` پیدا می‌کنید، مثلاً برای ذخیره‌ی گزارش تحویل، در یک مایگریشن از برنامه‌ی خودتان برای این ستون ایندکس بسازید.

## پیام‌ها به صورت JSON

پکیج یک handler دارد که ۵۰ پیام آخر را برمی‌گرداند. پکیج مسیری برای آن اضافه نمی‌کند، پس آدرس را خودتان انتخاب کنید:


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


پاسخ به این شکل است:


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


> [!WARNING]
> پیام‌ها ممکن است کد ورود داشته باشند. این مسیر را مانند نمونه فقط در محیط local اضافه کنید، یا آن را پشت ورودی بگذارید که فقط تیم شما به آن دسترسی دارد.

## صفحه‌ی پیام‌ها

می‌توانید صفحه‌ای را منتشر کنید که این پیام‌ها را نشان می‌دهد و خودش به‌روز می‌شود. مسیر آن را کنار مسیر بالا اضافه کنید. صفحه، پیام‌ها را از `/payamak` می‌خواند که در فایل منتشرشده یک مقدار ثابت است:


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


