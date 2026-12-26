# Events for sent and failed messages

Listen for each message that was sent or that failed.

`MessageSent` has the number, the message, and the receipt. `MessageFailed` has the number, the message, and the error. A listener that fails is reported, and doesn't fail the message.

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

