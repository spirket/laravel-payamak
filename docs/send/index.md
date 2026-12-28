# Send an SMS from Laravel

Send a text message to one Iranian mobile number, or the same text to many numbers.

To send a text message, pass the number to `To` and the text to `Send`. The receipt tells you which provider accepted the message, and the ID that the provider gave it:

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

You may write the number in any common form: `09121234567`, `+98 912 123 4567`, `00989121234567`, or `۰۹۱۲۱۲۳۴۵۶۷`. Only Iranian mobile numbers are accepted.

If the message can't be sent, you get an error that says why, and whether it is safe to try again. See [Error handling](../errors/index.md).

## One text to many numbers

To send the same text to several numbers, use `SendEach`. Each number has its own result, so one failure doesn't hide the others:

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

Each number also has its own row in the [stored messages](../stored/index.md) and its own [event](../events/index.md). A number that appears twice gets the text once.

Seven providers accept many numbers in one request, up to 200 at a time. For the others, the package makes one request for each number. The [table of features](../features/#more) shows the limit of each provider. With [failover](../failover/index.md) on, the next provider gets only the numbers that weren't sent.

If the provider fails for one number, the others still get the text. The package stops asking the provider when the provider itself has the problem:

- after one answer that says that the account has no credit or that the key is wrong
- after 3 requests in a row that didn't connect or got no clear answer
- after 5 requests in a row that got the answer "too many requests"
- after 20 requests in a row that were rejected for another reason

The numbers that are left go to the next provider. Without one they fail, and it is safe to send to them again.

This method sends text only. To send a template to many people, queue a [notification](../notifications/index.md) for each of them.

> [!WARNING]
> For thousands of numbers, call this method in a queued job, and turn off retries for that job. A job that runs again sends the text to every number again.

A provider that gets one number at a time can need minutes for a long list, and a job has a time limit. Split the list into jobs of about 1,000 numbers, and give them enough time. With [stored messages](../stored/#table) on, the rows are written during the sending. If a worker stops in the middle, the table shows who has the text, except for about the last second.

