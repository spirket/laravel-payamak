# ایونت‌های ارسال و خطای پیامک

به پیام‌های ارسال‌شده، پیام‌های ناموفق و کمبود اعتبار حساب‌ها گوش دهید.

پکیج بعد از هر پیام یک ایونت منتشر می‌کند تا بتوانید آن را ثبت کنید یا به کسی اطلاع دهید:

- **`MessageSent`** شماره، پیام، رسید و تلاش‌های ناموفق قبل از آن را دارد.
- **`MessageFailed`** شماره، پیام و خطا را دارد.
- **`CreditLow`** هنگام [کمبود اعتبار حساب](../reports/#alert) منتشر می‌شود.

برای نمونه، این listener هر خطا را در لاگ می‌نویسد:


```go
// listeners/log_failed_message.go
func LogFailedMessage(ctx context.Context, e payamak.MessageFailed) error {
	slog.ErrorContext(ctx, "A text message failed.", "error", e.Err)

	return nil
}

// سپس آن را به All در listeners/listeners.go اضافه کنید:
// laravel.Listen(LogFailedMessage),
```

```rust
// src/listeners/log_failed_message.rs
use laravel::event::{Event, listener};
use laravel_payamak::MessageFailed;

#[listener]
pub async fn log_failed_message(event: Event<MessageFailed>) {
    println!("a text message failed: {}", event.error);
}
```

```php
// app/Listeners/LogFailedMessage.php
namespace App\Listeners;

use Illuminate\Support\Facades\Log;
use Negahi\Payamak\Events\MessageFailed;

class LogFailedMessage
{
    // لاراول ۱۱ به بعد آن را خودش پیدا می‌کند. در لاراول ۱۰ آن را در EventServiceProvider ثبت کنید.
    public function handle(MessageFailed $event): void
    {
        Log::error('A text message failed.', ['error' => $event->exception->getMessage()]);
    }
}
```


اگر listener خطا بدهد، خطای آن گزارش می‌شود و روی پیام اثری ندارد.

