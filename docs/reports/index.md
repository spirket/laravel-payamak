# SMS delivery reports, credit, and sending later

Ask whether a message arrived, get an alert when the credit runs low, read the messages that people sent you, and send a text later.

The package can also ask a provider about your messages and your account, and leave a message with it until later. The [table of providers](../features/#more) says which provider does what.

## Sending later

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

- Only text can wait. In a template, give the provider a `text`.
- Providers that can't keep a message are skipped, so failover goes on to the next one that can. When none of them can, nothing is sent and you get an error.
- sms.ir takes a time from one hour to 365 days from now, and Najva from one minute.
- The package can't take a message back after the provider has it. To send a template later, or to be able to change your mind, delay a [queued notification](../notifications/index.md) in place of this. That works with every provider.

## What became of a message

A receipt means that the provider accepted the message. To know whether the phone got it, ask some time later:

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

- To ask in another request, keep the receipt's provider and ID. The [stored messages](../stored/index.md) and the [events](../events/index.md) have both.
- Kavenegar answers for 48 hours after the message, and Magfa for 24 hours.
- This is for text messages and templates. The documentation doesn't say whether it works for a call.

## Credit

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

The amount is a whole number, and money is always in rials: the package turns FarazSMS's tomans into rials, and drops a fraction of a rial. Melipayamak and Farapayamak count messages, so their unit is `messages`. The unit is empty when the provider's documentation doesn't say what it is.

To ask every provider that has a key in the settings:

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

The command `payamak:credit` shows the same in the terminal:

```text
Provider    Credit        Alert at  Status
kavenegar   1500032 rial  500000    OK
smsir       120           200       Low
```

A provider that doesn't answer has an error in its place.

## An alert when the credit is low

Set the credit that is low enough, for each provider that you want to watch:

```ini
# .env
KAVENEGAR_LOW_CREDIT=500000
SMSIR_LOW_CREDIT=200
PAYAMAK_LOW_CREDIT_NUMBERS=09121234567,09351234567
```

- The number is whole, and in the unit of [the credit](../reports/#credit), which is rials for money. The [table of providers](../features/#more) has the units.
- The package then runs `payamak:credit --alert` every hour by itself. Your application's scheduler must be running, as for any scheduled task.
- When the credit reaches the number, a warning goes to the log. `PAYAMAK_LOW_CREDIT_LOG=false` turns that off.
- The numbers in `PAYAMAK_LOW_CREDIT_NUMBERS` get a text message. An empty account can't send it, so turn on [failover](../failover/index.md) for this.
- Each alert comes once. It comes again only after the credit was above the number in between. The cache remembers this, so use a cache that every process shares, and not one in memory.
- In PHP, a `config/payamak.php` that you published before version 0.4 needs `low_credit` in its accounts. Copy it from the package's file.

For an email or any other notification, listen to `CreditLow` and send [a notification of your own](../notifications/#write):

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

- Each call returns up to 100 messages. Run it in a scheduled task.
- **Store what you get.** Kavenegar, Najva, sms.ir, Payam Resan, and Amoot give each message only once. FarazSMS, IPPanel, and Mediana give the newest messages again each time. For Ghasedak and Magfa the documentation isn't clear.
- A message has an ID at every provider except sms.ir, FarazSMS, and Magfa. Use it to skip the ones that you already have.
- Kavenegar, Ghasedak, and Najva need the line in `SENDER`.

## When the provider doesn't answer

You get a `*payamak.RequestError` in Go, an `Error::Request` in Rust, or a `RequestFailed` in PHP, with the provider, the reason, and [the code of the failure](../errors/#codes). Nothing was sent, so it is safe to ask again. There is no failover here, because only one provider knows the answer. A question that the package can't ask a provider is an `InvalidError`, an `Error::Invalid`, or an `InvalidSettings`.

## In a test

The [fake for tests](../tests/index.md) answers these questions too. A message is `delivered` unless you say otherwise:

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

