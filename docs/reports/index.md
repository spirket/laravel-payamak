# SMS delivery reports, credit, and scheduling

Check whether a message arrived, watch your credit, read received messages, and schedule a text.

You may ask a provider about your messages and your account, or give it a message to send later. The [table of features](../features/#more) shows which provider supports each of these.

## Scheduling a message

To send a text at a later time, pass the time to `At`:

```go
payamak.To(mobile).At(time.Now().Add(24*time.Hour)).Send(ctx, "فردا ساعت ده نوبت شماست.")
```

```rust
use laravel::time::{Dates, ToSpan};

let tomorrow = laravel::now().plus(1.day());
laravel_payamak::to(mobile).at(tomorrow).send("فردا ساعت ده نوبت شماست.").await?;
```

```php
Payamak::to($mobile)->at(now()->addDay())->send('فردا ساعت ده نوبت شماست.');
```

- Only text can be scheduled. For a template, give the provider a `text`.
- A provider that can't schedule messages is skipped, and failover continues with the next one. If none of them can, nothing is sent and you get an error.
- sms.ir accepts a time from one hour to 365 days ahead, and Najva from one minute ahead.

You can't cancel the message after the provider has it. To schedule a template, or to be able to cancel, delay a [queued notification](../notifications/index.md). That works with every provider.

## Delivery reports

A receipt means that the provider accepted the message. To find out whether it reached the phone, ask for its status some time later:

```go
receipt, err := payamak.To(mobile).Send(ctx, text)
// Later, with the same receipt:
status, err := payamak.Status(ctx, receipt)
if status == payamak.DeliveryDelivered {
	// The phone has it.
}
```

```rust
use laravel_payamak::DeliveryStatus;

let receipt = laravel_payamak::to(mobile).send(text).await?;
// Later, with the same receipt:
if laravel_payamak::status(&receipt).await? == DeliveryStatus::Delivered {
    // The phone has it.
}
```

```php
use Negahi\Payamak\DeliveryStatus;

$receipt = Payamak::to($mobile)->send($text);
// Later, with the same receipt:
if (Payamak::status($receipt) === DeliveryStatus::Delivered) {
    // The phone has it.
}
```

| Status | What it means |
| --- | --- |
| `pending` | The provider still has the message, or it waits for its time |
| `sent` | The operator has the message |
| `delivered` | The phone got the message |
| `undelivered` | The operator had the message, and the phone didn't get it |
| `blocked` | The number's owner blocked messages like this one |
| `failed` | The message never went out, or was canceled |
| `unknown` | The provider doesn't know, or answered something that this package doesn't know |

To ask in another request, keep the provider and the ID of the receipt. The [stored messages](../stored/index.md) and the [events](../events/index.md) have both. Kavenegar answers for 48 hours after the message, and Magfa for 24 hours.

Reports work for text and templates. The providers don't document whether they work for calls.

## Account credit

To read the credit of one provider, call `Credit` with its name:

```go
balance, err := payamak.Credit(ctx, payamak.Kavenegar)
// balance.Amount is 1500032, and balance.Unit is "rial".
```

```rust
let balance = laravel_payamak::credit("kavenegar").await?;
// balance.amount is 1500032, and balance.unit is "rial".
```

```php
$balance = Payamak::credit('kavenegar');
// $balance->amount is 1500032, and $balance->unit is "rial".
```

The amount is a whole number, and money is always in rials. The package converts the tomans of FarazSMS, and drops a fraction of a rial. Melipayamak and Farapayamak count messages, so their unit is `messages`. The unit is empty when the provider doesn't document it.

To read the credit of every provider that has a key, use `Credits`. A provider that doesn't answer has an error in place of its credit:

```go
credits, err := payamak.Credits(ctx)
for _, credit := range credits {
	// credit.Provider, credit.Balance, credit.Low(), and credit.Err when the provider didn't answer.
}
```

```rust
for credit in laravel_payamak::credits().await? {
    // credit.provider, credit.is_low(), and credit.result with the balance, or with the error.
}
```

```php
foreach (Payamak::credits() as $credit) {
    // $credit->provider, $credit->balance, $credit->isLow(), and $credit->error when the provider didn't answer.
}
```

The `payamak:credit` command prints the same list in the terminal:

```text
Provider    Credit        Alert at  Status
kavenegar   1500032 rial  500000    OK
smsir       120           200       Low
```

## Low-credit alerts

Set the amount at which you want an alert, for each provider that you want to watch:

```ini
# .env
KAVENEGAR_LOW_CREDIT=500000
SMSIR_LOW_CREDIT=200
PAYAMAK_LOW_CREDIT_NUMBERS=09121234567,09351234567
```

The amount is a whole number in the unit of [the provider's credit](../reports/#credit), which is rials for money. The package then runs `payamak:credit --alert` every hour. Your application's scheduler must be running, as for any scheduled task.

When the credit reaches the amount, two things happen:

- A warning goes to the log. To turn this off, set `PAYAMAK_LOW_CREDIT_LOG=false`.
- The numbers in `PAYAMAK_LOW_CREDIT_NUMBERS` get a text message. An empty account can't send it, so turn on [failover](../failover/index.md).

If none of the numbers gets the text, the next check sends it again. Otherwise, each alert is sent once, and again only after the credit has been above the amount in between. The cache remembers this, so use a cache that all processes share and not an in-memory one.

To send an email or another notification, listen for the `CreditLow` event and send [your own notification](../notifications/#write):

```go
// listeners/tell_about_credit.go
func TellAboutCredit(ctx context.Context, e payamak.CreditLow) error {
	admin, err := model.Find[models.User](ctx, 1)
	if err != nil {
		return err
	}

	return notification.Queue(ctx, notifications.LowCredit{Provider: e.Provider, Left: e.Balance.Amount}, admin)
}

// Then add it to All in listeners/listeners.go:
// laravel.Listen(TellAboutCredit),
```

```rust
// src/listeners/tell_about_credit.rs
use laravel::event::{Event, listener};
use laravel_payamak::CreditLow;

use crate::models::User;
use crate::notifications::LowCredit;

#[listener]
pub async fn tell_about_credit(event: Event<CreditLow>) -> laravel::Result<()> {
    let admin = User::find_or_fail(1).await?;
    let notice = LowCredit { provider: event.provider.clone(), left: event.balance.amount };

    laravel::notification::to(&admin).queue(notice).await
}
```

```php
// app/Listeners/TellAboutCredit.php
namespace App\Listeners;

use App\Models\User;
use App\Notifications\LowCredit;
use Negahi\Payamak\Events\CreditLow;

class TellAboutCredit
{
    public function handle(CreditLow $event): void
    {
        User::find(1)?->notify(new LowCredit($event->provider, $event->balance->amount));
    }
}
```

## Received messages

To read the messages that people sent to your line, call `Received` in a scheduled task. Each call returns up to 100 messages:

```go
messages, err := payamak.Received(ctx, payamak.Kavenegar)
for _, message := range messages {
	// message.From is "09121234567", and message.Text is what the person wrote.
}
```

```rust
for message in laravel_payamak::received("kavenegar").await? {
    // message.from is "09121234567", and message.text is what the person wrote.
}
```

```php
foreach (Payamak::received('kavenegar') as $message) {
    // $message->from is "09121234567", and $message->text is what the person wrote.
}
```

> [!WARNING]
> Store every message that you get. Kavenegar, Najva, sms.ir, Payam Resan, and Amoot return each message only once.

FarazSMS, IPPanel, and Mediana return the newest messages again each time. Ghasedak and Magfa don't document which way they work. To skip the messages that you already have, compare their IDs. Every provider gives an ID except sms.ir, FarazSMS, and Magfa.

Kavenegar, Ghasedak, and Najva need your line in the `SENDER` variable.

## Errors of these requests

When the provider doesn't answer, you get a `*payamak.RequestError` in Go, an `Error::Request` in Rust, or a `RequestFailed` in PHP. It has the provider, the reason, and [the error code](../errors/#codes). These requests send nothing, so you may repeat them. There is no failover here, because only one provider knows the answer.

If the package can't ask a provider that question, you get an `InvalidError`, an `Error::Invalid`, or an `InvalidSettings`.

## Testing these requests

The [fake for tests](../tests/index.md) answers these requests too. Every message is `delivered` unless you set another status:

```go
sms.Report(payamak.DeliveryBlocked)                                      // the status of every message
sms.Credit(payamak.Balance{Amount: 5000, Unit: "rial"})                  // the credit of every provider
sms.Receive(payamak.ReceivedMessage{From: "09121234567", Text: "سلام"})  // a received message, given once
```

```rust
sms.report(DeliveryStatus::Blocked);  // the status of every message
sms.credit(balance);                  // the credit of every provider
sms.receive([message]);               // a received message, given once
```

```php
$sms->reportAs(DeliveryStatus::Blocked);  // the status of every message
$sms->setCredit($balance);                // the credit of every provider
$sms->receive($message);                  // a received message, given once
```

