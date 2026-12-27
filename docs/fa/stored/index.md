# ذخیره‌ی پیامک‌های ارسالی در پایگاه داده

جدول و صفحه‌ی پیام‌ها را منتشر کنید، یا پیام‌ها را به شکل JSON بخوانید.

پکیج می‌تواند همه‌ی پیام‌ها را در یک جدول نگه دارد، برای گزارش یا برای صفحه‌ای که در زمان توسعه پیام‌ها را نشان می‌دهد. همه‌ی این‌ها خاموش است و هیچ‌کدام خودبه‌خود نمی‌آید: پایگاه داده‌ی برنامه‌ی شما فقط با migrationهای خود برنامه ساخته می‌شود.

## چه چیزی را می‌توانید منتشر کنید

| | PHP | Go و Rust |
| --- | --- | --- |
| **migrationها** | `php artisan vendor:publish --tag=payamak-migrations` | `laravel payamak:publish migrations` |
| **صفحه** | `php artisan vendor:publish --tag=payamak-views` | `laravel payamak:publish views` |
| **تنظیمات** | `php artisan vendor:publish --tag=payamak-config` | در کد |

با انتشار، فایل‌ها در برنامه‌ی شما کپی می‌شوند و از آن به بعد مال شما هستند. فایلی که از قبل هست دست نمی‌خورد.

## نگه داشتن پیام‌ها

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

## پیام‌ها به شکل JSON

پکیج یک handler دارد که ۵۰ پیام آخرِ ذخیره‌شده را برمی‌گرداند. مسیری برایش اضافه نمی‌کند، پس آدرس را خودتان انتخاب کنید:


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


پاسخش این شکلی است:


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


**پیام‌ها می‌توانند کد ورود داشته باشند**، پس این مسیر را مثل بالا فقط در محیط local اضافه کنید، یا پشت ورودی بگذارید که فقط تیم خودتان دارد.

## صفحه

اگر نمی‌خواهید صفحه‌ی خودتان را بسازید، صفحه‌ی پکیج را منتشر کنید و همان‌جا به آن هم آدرس بدهید. پیام‌ها را از `/payamak` می‌خواند، که در خود فایل ثابتی است که می‌توانید عوضش کنید، و خودش به‌روز می‌شود:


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


