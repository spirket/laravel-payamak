# رویدادهای ارسال و خطای پیامک

به هر پیامی که ارسال شده یا خطا داده گوش کنید.

`MessageSent` شماره، پیام، رسید و تلاش‌های ناموفق قبل از آن را دارد و `MessageFailed` شماره، پیام و خطا را. `CreditLow` برای [کم شدن اعتبار](../reports/#alert) است. خطای listener گزارش می‌شود، ولی ارسال پیام را خراب نمی‌کند.


```go
// listeners/log_failed_message.go
func LogFailedMessage(ctx context.Context, e payamak.MessageFailed) error {
	slog.ErrorContext(ctx, "A text message failed.", "error", e.Err)

	return nil
}

// Then add it to All in listeners/listeners.go:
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
    // Laravel 11 and later find this by itself. In Laravel 10, list it in EventServiceProvider.
    public function handle(MessageFailed $event): void
    {
        Log::error('A text message failed.', ['error' => $event->exception->getMessage()]);
    }
}
```


