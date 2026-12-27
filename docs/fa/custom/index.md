# اضافه کردن سرویس پیامک دلخواه

سرویس دلخواه شما هم با جایگزین خودکار، پترن و تست کار می‌کند.

## نوشتن سرویس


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


## استفاده از آن

حالا `PAYAMAK_PROVIDER=mypanel`، جایگزین خودکار، پترن و تست با آن کار می‌کنند. برای پترن، `text` خالی است و اسم پترن و مقدارهایش در delivery هست. اگر مشکل از شماره است، `payamak.Refused(...)`، `ProviderError::Refused(...)` یا `Result::refused(...)` برگردانید تا سراغ سرویس بعدی نرود. اگر پیام به دلیلی ارسال نشد که [کد](../errors/#codes) دارد، کد را هم بدهید: `payamak.Rejected(reason, payamak.FailureNoCredit)`، `ProviderError::Rejected(Failure::NoCredit, reason)` یا `Result::rejected($reason, Failure::NoCredit)`.

## اضافه کردن تماس صوتی

برای [تماس صوتی](../calls/index.md) در Go متد `Call` را هم بنویسید (`payamak.Caller`)، در Rust خط `const CALLS: bool = true` را اضافه کنید و در `send` به `delivery.voice` نگاه کنید، و در PHP از `Negahi\Payamak\Contracts\Caller` استفاده کنید. بدون آن، تماس از سرویس شما رد می‌شود.

