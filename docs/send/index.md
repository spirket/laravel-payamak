# Send an SMS from Laravel

One line sends a text message to an Iranian mobile number, or one text to many numbers.

```go
import payamak "github.com/spirket/laravel-payamak"

receipt, err := payamak.To("09121234567").Send(r, "سفارش شما ارسال شد.")
if err != nil {
	return web.Fail(err)
}
// receipt.Provider is "kavenegar", and receipt.ID is its number for the message.
```

```rust
let receipt = laravel_payamak::to("09121234567").send("سفارش شما ارسال شد.").await?;
// receipt.provider is "kavenegar", and receipt.id is its number for the message.
```

```php
use Negahi\Payamak\Facades\Payamak;

$receipt = Payamak::to('09121234567')->send('سفارش شما ارسال شد.');
// $receipt->provider is "kavenegar", and $receipt->id is its number for the message.
```

The number can be typed in any way: `09121234567`, `+98 912 123 4567`, `00989121234567`, or `۰۹۱۲۱۲۳۴۵۶۷`. Only Iranian mobile numbers work.

## One text to many numbers

```go
results, err := payamak.To("09121234567", "09351234567").SendEach(ctx, "فردا تعطیل هستیم.")
if err != nil {
	return err // Nothing was sent, such as when one of the numbers is wrong.
}
for _, sent := range results {
	if sent.Err != nil {
		slog.ErrorContext(ctx, "A text wasn't sent.", "error", sent.Err)
	}
	// Otherwise sent.Receipt is the receipt of sent.To.
}
```

```rust
let results = laravel_payamak::to_many(["09121234567", "09351234567"])
    .send_each("فردا تعطیل هستیم.")
    .await?; // With an error here, nothing was sent, such as when one of the numbers is wrong.
for sent in &results {
    if let Err(error) = &sent.result {
        println!("a text wasn't sent: {error}");
    }
    // Otherwise sent.result has the receipt of sent.to.
}
```

```php
// With an exception here, nothing was sent, such as when one of the numbers is wrong.
$results = Payamak::to('09121234567', '09351234567')->sendEach('فردا تعطیل هستیم.');
foreach ($results as $sent) {
    if ($sent->error !== null) {
        report($sent->error);
    }
    // Otherwise $sent->receipt is the receipt of $sent->to.
}
```

- Each number has its own result, its own row in the [stored messages](../stored/index.md), and its own [event](../events/index.md). A number that is there twice gets the text once.
- Seven providers get the numbers in one request, up to 200 at a time. The others get a request for each number. The [table of providers](../features/#more) says which.
- With [failover](../failover/index.md), the next provider gets only the numbers that weren't sent.
- With thousands of numbers, do this in a queued job, because each request takes time. A job that runs again sends to every number again, so don't let it retry.
- This is for text. For a template, queue a [notification](../notifications/index.md) for each number.

