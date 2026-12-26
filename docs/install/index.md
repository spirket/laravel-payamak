# Install Laravel Payamak in PHP, Go, or Rust

Add the package to an application in Laravel Go, Laravel Rust, or Laravel for PHP, and choose a provider.

| | |
| --- | --- |
| **Go** | `go get github.com/spirket/laravel-payamak` |
| **Rust** | `cargo add laravel-payamak` |
| **PHP** | `composer require spirket/laravel-payamak` |

Laravel for PHP finds the package by itself. In Go and Rust, add it to the application:

```go
import payamak "github.com/spirket/laravel-payamak"

laravel.Options{
	Packages: []laravel.Package{payamak.New()},
}
```

```rust
use laravel::Application;
use laravel_payamak::PayamakServiceProvider;

Application::configure().with_providers(|providers| {
    providers.add(PayamakServiceProvider::new());
})
```

Then run the application's migrations once. They make the table of the [inbox](../fake/index.md).

Without any setting, the provider is `fake` and nothing is really sent. For real messages, set a provider in `.env`:

```ini
PAYAMAK_PROVIDER=kavenegar
KAVENEGAR_API_KEY=your-key
KAVENEGAR_SENDER=2000500666
```

