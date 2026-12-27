# Install Laravel Payamak in PHP, Go, or Rust

Add the package to an application in Laravel for PHP, Laravel Go, or Laravel Rust, and choose a provider.

Install the package in your application:

```sh
go get github.com/spirket/laravel-payamak
```

```sh
cargo add laravel-payamak
```

```sh
composer require spirket/laravel-payamak
```

In PHP, Laravel discovers the service provider, so no other step is needed. In Go and Rust, register the package in your application:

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

Until you configure a provider, the package uses the `fake` provider, which sends nothing. To send real messages, set a provider and its key in `.env`:

```ini
# .env
PAYAMAK_PROVIDER=kavenegar
KAVENEGAR_API_KEY=your-key
KAVENEGAR_SENDER=2000500666
```

You may also [keep the accounts in your database](../accounts/index.md), so that an admin can change them in a panel.

> [!NOTE]
> The package doesn't change your database and adds no routes. To keep a history of messages, or to read them in a page during development, [publish the migrations and the page](../stored/index.md).

