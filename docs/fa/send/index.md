# ارسال پیامک در لاراول

با یک خط به یک شماره‌ی موبایل ایران پیامک بفرستید.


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


شماره را هر طور بنویسید قبول است: `09121234567`، `+98 912 123 4567`، `00989121234567` یا `۰۹۱۲۱۲۳۴۵۶۷`. فقط شماره‌ی موبایل ایران پشتیبانی می‌شود.

## یک متن به چند شماره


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


- هر شماره نتیجه‌ی خودش، ردیف خودش در [پیام‌های ذخیره‌شده](../stored/index.md) و [رویداد](../events/index.md) خودش را دارد. شماره‌ای که دو بار آمده باشد متن را یک بار می‌گیرد.
- هفت سرویس شماره‌ها را در یک درخواست می‌گیرند، هر بار حداکثر ۲۰۰ شماره. برای بقیه، هر شماره یک درخواست جدا دارد. اینکه کدام سرویس چطور است در [جدول امکانات](../features/index.md) آمده است.
- اگر [جایگزین خودکار](../failover/index.md) روشن باشد، سرویس بعدی فقط شماره‌هایی را می‌گیرد که ارسال نشده‌اند.
- برای هزاران شماره، این کار را در یک job در صف انجام دهید، چون هر درخواست زمان می‌برد. اگر job دوباره اجرا شود به همه‌ی شماره‌ها دوباره می‌فرستد، پس تلاش دوباره را برایش خاموش کنید.
- این فقط برای متن است. برای پترن، برای هر شماره یک [نوتیفیکیشن](../notifications/index.md) در صف بگذارید.

