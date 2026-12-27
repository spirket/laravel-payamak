# گزارش تحویل پیامک، اعتبار و ارسال زمان‌دار

بپرسید پیام رسیده یا نه، اعتبار و پیامک‌های دریافتی را بخوانید و متن را بعداً بفرستید.

پکیج می‌تواند درباره‌ی پیام‌ها و حسابتان از سرویس بپرسد، یا پیامی را به آن بدهد تا بعداً ارسال کند. اینکه هر سرویس کدام را دارد در [امکانات هر سرویس](../features/index.md) است.

## ارسال زمان‌دار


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


- فقط متن می‌تواند منتظر بماند. در پترن، برای آن سرویس `text` بنویسید.
- سرویسی که ارسال زمان‌دار ندارد رد می‌شود و اگر جایگزین خودکار روشن باشد نوبت سرویس بعدی است. اگر هیچ‌کدام نتوانند، چیزی ارسال نمی‌شود و خطا می‌گیرید.
- sms.ir زمانی از یک ساعت تا ۳۶۵ روز بعد را قبول می‌کند و نجوا از یک دقیقه بعد.
- وقتی پیام به سرویس رسید، پکیج نمی‌تواند آن را پس بگیرد. اگر می‌خواهید پترن را بعداً بفرستید یا شاید پشیمان شوید، به‌جای این یک [نوتیفیکیشن در صف](../notifications/index.md) را با تأخیر بفرستید. این روش با همه‌ی سرویس‌ها کار می‌کند.

## وضعیت پیام

رسید یعنی سرویس پیام را قبول کرده است. برای اینکه بدانید به گوشی رسیده، کمی بعد بپرسید:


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


| وضعیت | معنی |
| --- | --- |
| `pending` | پیام هنوز پیش سرویس است یا منتظر زمانش است |
| `sent` | پیام به مخابرات رسیده است |
| `delivered` | پیام به گوشی رسیده است |
| `undelivered` | پیام به مخابرات رسیده ولی به گوشی نرسیده است |
| `blocked` | صاحب شماره این نوع پیام را بسته است |
| `failed` | پیام ارسال نشده یا لغو شده است |
| `unknown` | سرویس نمی‌داند، یا پاسخی داده که پکیج نمی‌شناسد |

- برای پرسیدن در یک درخواست دیگر، سرویس و شناسه‌ی رسید را نگه دارید. [پیام‌های ذخیره‌شده](../stored/index.md) و [رویدادها](../events/index.md) هر دو را دارند.
- کاوه‌نگار تا ۴۸ ساعت بعد از پیام پاسخ می‌دهد و مگفا تا ۲۴ ساعت.
- این برای متن و پترن است. مستندات نمی‌گوید برای تماس صوتی هم کار می‌کند یا نه.

## اعتبار


```go
balance, err := payamak.Credit(ctx, payamak.Kavenegar)
// balance.Amount is 1500032, and balance.Unit is "rial".
```

```rust
let balance = laravel_payamak::credit("kavenegar").await?;
// balance.amount is 1500032.0, and balance.unit is "rial".
```

```php
$balance = Payamak::credit('kavenegar');
// $balance->amount is 1500032.0, and $balance->unit is "rial".
```


اگر مستندات سرویس واحد را نگفته باشد، واحد خالی است، پس یک بار عدد را با پنل مقایسه کنید. می‌توانید این را در یک کار زمان‌بندی‌شده بگذارید تا قبل از تمام شدن اعتبار خبرتان کند.

## پیامک‌های دریافتی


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


- هر بار حداکثر ۱۰۰ پیام برمی‌گردد. آن را در یک کار زمان‌بندی‌شده اجرا کنید.
- **هر چه گرفتید ذخیره کنید.** کاوه‌نگار، نجوا، sms.ir و پیام‌رسان هر پیام را فقط یک بار می‌دهند. فراز اس‌ام‌اس، آی‌پی‌پنل و مدیانا هر بار جدیدترین پیام‌ها را دوباره می‌دهند. برای قاصدک و مگفا مستندات روشن نیست.
- پیام در همه‌ی سرویس‌ها شناسه دارد، به‌جز sms.ir، فراز اس‌ام‌اس و مگفا. با شناسه، پیام‌هایی را که قبلاً گرفته‌اید رد کنید.
- کاوه‌نگار، قاصدک و نجوا شماره‌ی خط (`SENDER`) را لازم دارند.

## وقتی سرویس پاسخ نمی‌دهد

در Go خطای `*payamak.RequestError`، در Rust `Error::Request` و در PHP `RequestFailed` می‌گیرید که سرویس و دلیل را دارد. چیزی ارسال نشده، پس دوباره پرسیدن بی‌خطر است. اینجا جایگزین خودکار وجود ندارد، چون پاسخ را فقط همان سرویس می‌داند. اگر پکیج نتواند چیزی را از سرویسی بپرسد، خطا `InvalidError`، `Error::Invalid` یا `InvalidSettings` است.

## در تست

[سرویس fake تست](../tests/index.md) به این سؤال‌ها هم پاسخ می‌دهد. وضعیت پیام `delivered` است، مگر اینکه چیز دیگری بگویید:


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


