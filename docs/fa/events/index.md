# رویدادهای ارسال و خطای پیامک

به هر پیامی که ارسال شده یا خطا داده گوش کنید.

`MessageSent` شماره، پیام و رسید را دارد و `MessageFailed` شماره، پیام و خطا را. خطای listener گزارش می‌شود، ولی ارسال پیام را خراب نمی‌کند.


```go
laravel.Listen(func(ctx context.Context, e payamak.MessageFailed) error {
	slog.ErrorContext(ctx, "A text message failed.", "error", e.Err)

	return nil
})
```

```rust
use laravel::event::{Event, listener};
use laravel_payamak::MessageFailed;

#[listener]
pub async fn log_failure(event: Event<MessageFailed>) {
    println!("a text message failed: {}", event.error);
}
```

```php
use Illuminate\Support\Facades\Event;
use Illuminate\Support\Facades\Log;
use Negahi\Payamak\Events\MessageFailed;

Event::listen(function (MessageFailed $event) {
    Log::error('A text message failed.', ['error' => $event->exception->getMessage()]);
});
```


