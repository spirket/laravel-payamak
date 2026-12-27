# افزودن سرویس پیامک دلخواه

سرویسی را که در پکیج نیست اضافه کنید و از آن با جایگزین خودکار، پترن و تست استفاده کنید.

اگر سرویس شما در پکیج نیست، می‌توانید آن را اضافه کنید. جایگزین خودکار، پترن و تست با آن هم کار می‌کنند.

## نوشتن سرویس

هر سرویس یک متد دارد که پیام را ارسال می‌کند و شناسه‌ی آن را برمی‌گرداند:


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


مقداری که برمی‌گردانید ادامه‌ی کار را مشخص می‌کند:

- **شناسه:** پیام ارسال شده است.
- **رد شده (Rejected):** پیام ارسال نشده است و جایگزین خودکار ادامه می‌دهد. می‌توانید [کد خطا](../errors/#codes) را هم اضافه کنید: در Go با `payamak.Rejected(reason, payamak.FailureNoCredit)`، در Rust با `ProviderError::Rejected(Failure::NoCredit, reason)` و در PHP با `Result::rejected($reason, Failure::NoCredit)`.
- **پذیرفته‌نشده (Refused):** مشکل از شماره است و جایگزین خودکار متوقف می‌شود. `payamak.Refused(...)`، `ProviderError::Refused(...)` یا `Result::refused(...)` را برگردانید.
- **هر خطای دیگر:** ممکن است پیام ارسال شده باشد، پس نتیجه نامشخص است.

## استفاده از سرویس

`PAYAMAK_PROVIDER=mypanel` را تنظیم کنید یا نام آن را به `PAYAMAK_FAILOVER` اضافه کنید. برای پترن، مقدار `text` در delivery خالی است و نام پترن و مقدارهای آن در delivery قرار دارند.

## پشتیبانی از تماس صوتی

برای پشتیبانی از [تماس صوتی](../calls/index.md)، در Go متد `Call` را اضافه کنید (`payamak.Caller`) و در PHP اینترفیس `Negahi\Payamak\Contracts\Caller` را پیاده‌سازی کنید. در Rust مقدار `const CALLS: bool = true` را تنظیم کنید و در `send` مقدار `delivery.voice` را بررسی کنید. بدون این کار، تماس‌ها از سرویس شما عبور می‌کنند.

