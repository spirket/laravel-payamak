# نصب Laravel Payamak در PHP، Go یا Rust

پکیج را به برنامه‌ای در Laravel برای PHP، Laravel Go یا Laravel Rust اضافه و یک سرویس انتخاب کنید.

پکیج را در برنامه‌ی خود نصب کنید:


```sh
go get github.com/spirket/laravel-payamak
```

```sh
cargo add laravel-payamak
```

```sh
composer require spirket/laravel-payamak
```


در PHP، لاراول سرویس‌پروایدر پکیج را خودش پیدا می‌کند و کار دیگری لازم نیست. در Go و Rust، پکیج را در برنامه ثبت کنید:


```go
// bootstrap/app.go
import (
	"github.com/spirket/laravel-payamak"
	"go.laravel.com"
)

func Options() laravel.Options {
	return laravel.Options{
		// محتوای فعلی را نگه دارید و پکیج را اضافه کنید:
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
    // محتوای فعلی را نگه دارید و پکیج را اضافه کنید:
    Application::configure().with_providers(|providers| {
        providers.add(PayamakServiceProvider::new());
    })
}
```


تا زمانی که سرویسی تنظیم نکرده باشید، پکیج از سرویس `fake` استفاده می‌کند که چیزی ارسال نمی‌کند. برای ارسال واقعی، سرویس و کلید آن را در `.env` بنویسید:


```ini
# .env
PAYAMAK_PROVIDER=kavenegar
KAVENEGAR_API_KEY=your-key
KAVENEGAR_SENDER=2000500666
```


همچنین می‌توانید [حساب‌ها را در دیتابیس نگه دارید](../accounts/index.md) تا مدیر سایت آن‌ها را از پنل تغییر دهد.

> [!NOTE]
> پکیج دیتابیس شما را تغییر نمی‌دهد و مسیری اضافه نمی‌کند. برای نگه داشتن سابقه‌ی پیام‌ها یا خواندن آن‌ها در یک صفحه هنگام توسعه، [مایگریشن‌ها و صفحه را منتشر کنید](../stored/index.md).

