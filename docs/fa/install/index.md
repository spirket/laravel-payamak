# نصب Laravel Payamak در PHP، Go یا Rust

پکیج را به برنامه‌ای در Laravel Go، Laravel Rust یا Laravel برای PHP اضافه کنید و یک سرویس انتخاب کنید.


| | |
| --- | --- |
| **Go** | `go get github.com/spirket/laravel-payamak` |
| **Rust** | `cargo add laravel-payamak` |
| **PHP** | `composer require spirket/laravel-payamak` |


لاراول PHP خودش پکیج را پیدا می‌کند و کار دیگری لازم نیست. در Go و Rust آن را به برنامه اضافه کنید:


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


پکیج جدولی نمی‌سازد و مسیر یا صفحه‌ای هم اضافه نمی‌کند. اگر می‌خواهید پیام‌ها را در یک صفحه ببینید یا برای گزارش نگه دارید، [هر چه لازم دارید منتشر کنید](../stored/index.md).

بدون هیچ تنظیمی، سرویس `fake` است و چیزی واقعاً ارسال نمی‌شود. برای پیام واقعی، سرویس را در `.env` مشخص کنید، یا [حساب‌ها را در پایگاه داده نگه دارید](../accounts/index.md):


```ini
# .env
PAYAMAK_PROVIDER=kavenegar
KAVENEGAR_API_KEY=your-key
KAVENEGAR_SENDER=2000500666
```


