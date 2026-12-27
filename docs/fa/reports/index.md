# گزارش تحویل پیامک، اعتبار و زمان‌بندی

رسیدن پیام را بررسی کنید، اعتبار را زیر نظر بگیرید، پیامک‌های دریافتی را بخوانید و متن را زمان‌بندی کنید.

می‌توانید درباره‌ی پیام‌ها و حساب خود از سرویس بپرسید، یا پیامی را برای ارسال در زمان دیگری به آن بسپارید. [جدول امکانات](../features/#more) نشان می‌دهد هر سرویس از کدام موارد پشتیبانی می‌کند.

## زمان‌بندی پیام

برای ارسال متن در زمانی دیگر، زمان را به `At` بدهید:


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


- فقط متن را می‌توان زمان‌بندی کرد. برای پترن، گزینه‌ی `text` را برای آن سرویس بنویسید.
- پکیج از سرویسی که زمان‌بندی ندارد عبور می‌کند و جایگزین خودکار به سراغ سرویس بعدی می‌رود. اگر هیچ سرویسی نتواند، چیزی ارسال نمی‌شود و خطا می‌گیرید.
- sms.ir زمانی بین یک ساعت تا ۳۶۵ روز بعد را می‌پذیرد و نجوا از یک دقیقه بعد.

بعد از اینکه سرویس پیام را گرفت، نمی‌توانید آن را لغو کنید. برای زمان‌بندی پترن، یا برای اینکه امکان لغو داشته باشید، یک [نوتیفیکیشن در صف](../notifications/index.md) را با تأخیر ارسال کنید. این روش با همه‌ی سرویس‌ها کار می‌کند.

## گزارش تحویل

رسید یعنی سرویس پیام را پذیرفته است. برای اطلاع از رسیدن پیام به گوشی، کمی بعد وضعیت آن را بپرسید:


```go
receipt, err := payamak.To(mobile).Send(ctx, text)
// مدتی بعد، با همان رسید:
status, err := payamak.Status(ctx, receipt)
if status == payamak.DeliveryDelivered {
	// پیام به گوشی رسیده است.
}
```

```rust
use laravel_payamak::DeliveryStatus;

let receipt = laravel_payamak::to(mobile).send(text).await?;
// مدتی بعد، با همان رسید:
if laravel_payamak::status(&receipt).await? == DeliveryStatus::Delivered {
    // پیام به گوشی رسیده است.
}
```

```php
use Negahi\Payamak\DeliveryStatus;

$receipt = Payamak::to($mobile)->send($text);
// مدتی بعد، با همان رسید:
if (Payamak::status($receipt) === DeliveryStatus::Delivered) {
    // پیام به گوشی رسیده است.
}
```


| وضعیت | معنی |
| --- | --- |
| `pending` | پیام هنوز نزد سرویس است یا در انتظار زمان ارسال است |
| `sent` | پیام به مخابرات رسیده است |
| `delivered` | پیام به گوشی رسیده است |
| `undelivered` | پیام به مخابرات رسیده اما به گوشی نرسیده است |
| `blocked` | صاحب شماره این نوع پیام را مسدود کرده است |
| `failed` | پیام ارسال نشده یا لغو شده است |
| `unknown` | سرویس وضعیت را نمی‌داند، یا پاسخ آن برای پکیج ناشناخته است |

برای پرسیدن وضعیت در درخواستی دیگر، نام سرویس و شناسه‌ی رسید را نگه دارید. [پیام‌های ذخیره‌شده](../stored/index.md) و [ایونت‌ها](../events/index.md) هر دو را دارند. کاوه‌نگار تا ۴۸ ساعت و مگفا تا ۲۴ ساعت بعد از ارسال پاسخ می‌دهند.

گزارش تحویل برای متن و پترن کار می‌کند. سرویس‌ها مستند نکرده‌اند که برای تماس صوتی هم کار می‌کند یا نه.

## اعتبار حساب

برای خواندن اعتبار یک سرویس، `Credit` را با نام آن فراخوانی کنید:


```go
balance, err := payamak.Credit(ctx, payamak.Kavenegar)
// مقدار balance.Amount برابر 1500032 و balance.Unit برابر "rial" است.
```

```rust
let balance = laravel_payamak::credit("kavenegar").await?;
// مقدار balance.amount برابر 1500032 و balance.unit برابر "rial" است.
```

```php
$balance = Payamak::credit('kavenegar');
// مقدار $balance->amount برابر 1500032 و $balance->unit برابر "rial" است.
```


مقدار اعتبار عدد صحیح است و پول همیشه به ریال است. پکیج تومان فراز اس‌ام‌اس را به ریال تبدیل و کسر ریال را حذف می‌کند. ملی‌پیامک و فراپیامک تعداد پیام را برمی‌گردانند و واحد آن‌ها `messages` است. اگر سرویس واحد را مستند نکرده باشد، واحد خالی است.

برای خواندن اعتبار همه‌ی سرویس‌هایی که کلید دارند از `Credits` استفاده کنید. سرویسی که پاسخ ندهد، به‌جای اعتبار یک خطا دارد:


```go
credits, err := payamak.Credits(ctx)
for _, credit := range credits {
	// شامل credit.Provider، credit.Balance، credit.Low() و در صورت پاسخ ندادن سرویس credit.Err
}
```

```rust
for credit in laravel_payamak::credits().await? {
    // شامل credit.provider، credit.is_low() و credit.result که اعتبار یا خطا را دارد
}
```

```php
foreach (Payamak::credits() as $credit) {
    // شامل $credit->provider، $credit->balance، $credit->isLow() و در صورت پاسخ ندادن سرویس $credit->error
}
```


دستور `payamak:credit` همین فهرست را در ترمینال چاپ می‌کند:


```text
Provider    Credit        Alert at  Status
kavenegar   1500032 rial  500000    OK
smsir       120           200       Low
```


## هشدار کمبود اعتبار

برای هر سرویسی که می‌خواهید زیر نظر باشد، مقداری را بنویسید که با رسیدن به آن هشدار بگیرید:


```ini
# .env
KAVENEGAR_LOW_CREDIT=500000
SMSIR_LOW_CREDIT=200
PAYAMAK_LOW_CREDIT_NUMBERS=09121234567,09351234567
```


این مقدار یک عدد صحیح و به واحد [اعتبار همان سرویس](../reports/#credit) است که برای پول، ریال است. پکیج هر ساعت `payamak:credit --alert` را اجرا می‌کند. زمان‌بند (scheduler) برنامه‌ی شما باید مثل هر کار زمان‌بندی‌شده‌ی دیگر در حال اجرا باشد.

وقتی اعتبار به این مقدار برسد، دو اتفاق می‌افتد:

- یک هشدار در لاگ نوشته می‌شود. برای خاموش کردن آن، `PAYAMAK_LOW_CREDIT_LOG=false` را تنظیم کنید.
- شماره‌های `PAYAMAK_LOW_CREDIT_NUMBERS` پیامک می‌گیرند. حساب بدون اعتبار نمی‌تواند این پیامک را ارسال کند، پس [جایگزین خودکار](../failover/index.md) را روشن کنید.

اگر پیامک به هیچ‌کدام از شماره‌ها ارسال نشود، بررسی بعدی دوباره آن را می‌فرستد. در غیر این صورت، هر هشدار یک بار ارسال می‌شود و فقط زمانی تکرار می‌شود که اعتبار در این فاصله از آن مقدار بالاتر رفته باشد. این وضعیت در کش می‌ماند، بنابراین از کشی استفاده کنید که بین همه‌ی پردازش‌ها مشترک است و نه کش داخل حافظه.

برای ارسال ایمیل یا نوتیفیکیشن دیگر، به ایونت `CreditLow` گوش دهید و [نوتیفیکیشن خودتان](../notifications/#write) را ارسال کنید:


```go
// listeners/tell_about_credit.go
func TellAboutCredit(ctx context.Context, e payamak.CreditLow) error {
	admin, err := model.Find[models.User](ctx, 1)
	if err != nil {
		return err
	}

	return notification.Queue(ctx, notifications.LowCredit{Provider: e.Provider, Left: e.Balance.Amount}, admin)
}

// سپس آن را به All در listeners/listeners.go اضافه کنید:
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


## پیامک‌های دریافتی

برای خواندن پیام‌هایی که به خط شما ارسال شده‌اند، `Received` را در یک کار زمان‌بندی‌شده فراخوانی کنید. هر بار حداکثر ۱۰۰ پیام برمی‌گردد:


```go
messages, err := payamak.Received(ctx, payamak.Kavenegar)
for _, message := range messages {
	// مقدار message.From برابر "09121234567" و message.Text متن فرستنده است.
}
```

```rust
for message in laravel_payamak::received("kavenegar").await? {
    // مقدار message.from برابر "09121234567" و message.text متن فرستنده است.
}
```

```php
foreach (Payamak::received('kavenegar') as $message) {
    // مقدار $message->from برابر "09121234567" و $message->text متن فرستنده است.
}
```


> [!WARNING]
> همه‌ی پیام‌هایی را که می‌گیرید ذخیره کنید. کاوه‌نگار، نجوا، sms.ir، پیام‌رسان و آموت هر پیام را فقط یک بار برمی‌گردانند.

فراز اس‌ام‌اس، آی‌پی‌پنل و مدیانا هر بار جدیدترین پیام‌ها را دوباره برمی‌گردانند. قاصدک و مگفا مستند نکرده‌اند که کدام رفتار را دارند. برای رد کردن پیام‌های تکراری، شناسه‌ی آن‌ها را مقایسه کنید. همه‌ی سرویس‌ها به‌جز sms.ir، فراز اس‌ام‌اس و مگفا شناسه می‌دهند.

کاوه‌نگار، قاصدک و نجوا به شماره‌ی خط شما در متغیر `SENDER` نیاز دارند.

## خطای این درخواست‌ها

وقتی سرویس پاسخ ندهد، در Go خطای `*payamak.RequestError`، در Rust خطای `Error::Request` و در PHP خطای `RequestFailed` می‌گیرید که نام سرویس، دلیل و [کد خطا](../errors/#codes) را دارد. این درخواست‌ها چیزی ارسال نمی‌کنند، پس تکرار آن‌ها بی‌خطر است. در اینجا جایگزین خودکار وجود ندارد، چون پاسخ را فقط همان سرویس دارد.

اگر پکیج نتواند چنین پرسشی را از یک سرویس بپرسد، خطای `InvalidError`، `Error::Invalid` یا `InvalidSettings` می‌گیرید.

## تست این درخواست‌ها

[fake مخصوص تست](../tests/index.md) به این درخواست‌ها هم پاسخ می‌دهد. وضعیت همه‌ی پیام‌ها `delivered` است، مگر اینکه وضعیت دیگری تنظیم کنید:


```go
sms.Report(payamak.DeliveryBlocked)                                      // وضعیت همه‌ی پیام‌ها
sms.Credit(payamak.Balance{Amount: 5000, Unit: "rial"})                  // اعتبار همه‌ی سرویس‌ها
sms.Receive(payamak.ReceivedMessage{From: "09121234567", Text: "سلام"})  // یک پیامک دریافتی که یک بار برمی‌گردد
```

```rust
sms.report(DeliveryStatus::Blocked);  // وضعیت همه‌ی پیام‌ها
sms.credit(balance);                  // اعتبار همه‌ی سرویس‌ها
sms.receive([message]);               // یک پیامک دریافتی که یک بار برمی‌گردد
```

```php
$sms->reportAs(DeliveryStatus::Blocked);  // وضعیت همه‌ی پیام‌ها
$sms->setCredit($balance);                // اعتبار همه‌ی سرویس‌ها
$sms->receive($message);                  // یک پیامک دریافتی که یک بار برمی‌گردد
```


