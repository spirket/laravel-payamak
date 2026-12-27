# Add your own SMS provider

A provider of your own works with failover, templates, and tests.

## Writing the provider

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

## Using it

Then `PAYAMAK_PROVIDER=mypanel`, failover, templates, and tests work with it. For a template, `text` is empty and the delivery has the template and its params. When the number is the problem, answer `payamak.Refused(...)`, `ProviderError::Refused(...)`, or `Result::refused(...)`, and failover stops. When it isn't sent for a reason that has [a code](../errors/#codes), give the code: `payamak.Rejected(reason, payamak.FailureNoCredit)`, `ProviderError::Rejected(Failure::NoCredit, reason)`, or `Result::rejected($reason, Failure::NoCredit)`.

## Adding voice calls

For [voice calls](../calls/index.md), add a `Call` method in Go (`payamak.Caller`), `const CALLS: bool = true` in Rust and look at `delivery.voice` in `send`, or implement `Negahi\Payamak\Contracts\Caller` in PHP. Without it, a call skips your provider.

