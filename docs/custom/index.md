# Add a custom SMS provider

Add a provider that the package doesn't have, and use it with failover, templates, and tests.

If the package doesn't have your provider, you may add it. Failover, templates, and tests work with it too.

## Writing the provider

A provider has one method, which sends a message and returns its ID:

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

What you return decides what happens next:

- **The ID:** the message was sent.
- **Rejected:** the message wasn't sent, and failover continues. You may add [an error code](../errors/#codes): `payamak.Rejected(reason, payamak.FailureNoCredit)` in Go, `ProviderError::Rejected(Failure::NoCredit, reason)` in Rust, or `Result::rejected($reason, Failure::NoCredit)` in PHP.
- **Refused:** the number is the problem, and failover stops. Return `payamak.Refused(...)`, `ProviderError::Refused(...)`, or `Result::refused(...)`.
- **Any other error:** the message may have been sent, so it is unconfirmed.

## Using the provider

Set `PAYAMAK_PROVIDER=mypanel`, or add the name to `PAYAMAK_FAILOVER`. For a template, the `text` of the delivery is empty, and the delivery has the template and its params.

## Supporting voice calls

To support [voice calls](../calls/index.md), add a `Call` method in Go (`payamak.Caller`), or implement `Negahi\Payamak\Contracts\Caller` in PHP. In Rust, set `const CALLS: bool = true` and check `delivery.voice` in `send`. Without this, calls skip your provider.

