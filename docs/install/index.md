# Install Laravel Payamak in PHP, Go, or Rust

Add the package to an application in Laravel Go, Laravel Rust, or Laravel for PHP, and choose a provider.

| | |
| --- | --- |
| **Go** | `go get github.com/spirket/laravel-payamak` |
| **Rust** | `cargo add laravel-payamak` |
| **PHP** | `composer require spirket/laravel-payamak` |

Laravel for PHP finds the package by itself, so there is nothing more to add. In Go and Rust, add it to the application:

```go
// bootstrap/app.go
import (
	"github.com/spirket/laravel-payamak"
	"go.laravel.com"
)

func Options() laravel.Options {
	return laravel.Options{
		// Keep what is here already, and add the package:
		Packages: []laravel.Package{
			payamak.New(),
		},
	}
}
```

```rust
// src/app.rs
use laravel::Application;
use laravel::foundation::ApplicationBuilder;
use laravel_payamak::PayamakServiceProvider;

pub fn configure() -> ApplicationBuilder {
    // Keep what is here already, and add the package:
    Application::configure().with_providers(|providers| {
        providers.add(PayamakServiceProvider::new());
    })
}
```

The package makes no table, and it adds no route and no page. To see the messages in a page, or to keep a report of them, [publish what you need](../stored/index.md).

Without any setting, the provider is `fake` and nothing is really sent. For real messages, set a provider in `.env`, or [keep the accounts in your database](../accounts/index.md):

```ini
# .env
PAYAMAK_PROVIDER=kavenegar
KAVENEGAR_API_KEY=your-key
KAVENEGAR_SENDER=2000500666
```

