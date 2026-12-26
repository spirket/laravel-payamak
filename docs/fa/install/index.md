# نصب Laravel Payamak در PHP، Go یا Rust

پکیج را به برنامه‌ای در Laravel Go، Laravel Rust یا Laravel برای PHP اضافه کنید و یک سرویس انتخاب کنید.


| | |
| --- | --- |
| **Go** | `go get github.com/spirket/laravel-payamak` |
| **Rust** | `cargo add laravel-payamak` |
| **PHP** | `composer require spirket/laravel-payamak` |


لاراول PHP خودش پکیج را پیدا می‌کند. در Go و Rust آن را به برنامه اضافه کنید:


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


بعد یک بار migrationهای برنامه را اجرا کنید تا جدول [صفحه‌ی پیام‌ها](../fake/index.md) ساخته شود.

بدون هیچ تنظیمی، سرویس `fake` است و چیزی واقعاً ارسال نمی‌شود. برای پیام واقعی، سرویس را در `.env` مشخص کنید:


```ini
PAYAMAK_PROVIDER=kavenegar
KAVENEGAR_API_KEY=your-key
KAVENEGAR_SENDER=2000500666
```


