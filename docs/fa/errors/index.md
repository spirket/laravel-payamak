# خطاهای ارسال پیامک

سه نوع خطا، و اینکه بعد از کدام‌ها تلاش دوباره بی‌خطر است.

سه نوع خطا داریم:

- **پیام اشتباه است:** شماره، متن یا پترن ایراد دارد و از هیچ سرویسی چیزی خواسته نشده است.
- **ارسال نشد:** هیچ سرویسی پیام را نفرستاد. دلیل هر سرویس در خطا هست و تلاش دوباره مشکلی ندارد. اگر مشکل از شماره باشد، `recipient` روشن است.
- **معلوم نیست:** شاید سرویسی پیام را فرستاده باشد. با تلاش دوباره ممکن است پیام دو بار برسد.


```go
_, err := payamak.To(mobile).Send(ctx, text)
if _, ok := errors.AsType[*payamak.InvalidError](err); ok {
	// The number, the text, or the template is wrong. No provider was asked.
} else if failed, ok := errors.AsType[*payamak.FailedError](err); ok && failed.Recipient {
	// The number doesn't exist, or its owner blocked messages like this one.
} else if ok {
	// No provider sent it. failed.Attempts has each one's reason, and trying again is safe.
} else if _, ok := errors.AsType[*payamak.UnconfirmedError](err); ok {
	// A provider may have sent it. Trying again could send it twice.
}
```

```rust
use laravel_payamak::Error;

match laravel_payamak::to(mobile).send(text).await {
    Ok(receipt) => println!("sent by {}", receipt.provider),
    // The number, the text, or the template is wrong. No provider was asked.
    Err(Error::Invalid(reason)) => println!("{reason}"),
    // The number doesn't exist, or its owner blocked messages like this one.
    Err(Error::Failed { recipient: true, .. }) => println!("check the number"),
    // No provider sent it. Each attempt has a reason, and trying again is safe.
    Err(Error::Failed { attempts, .. }) => println!("{attempts:?}"),
    // A provider may have sent it. Trying again could send it twice.
    Err(error) => println!("{error}"),
}
```

```php
use Negahi\Payamak\Exceptions\InvalidMessage;
use Negahi\Payamak\Exceptions\SendFailed;
use Negahi\Payamak\Exceptions\SendUnconfirmed;

try {
    Payamak::to($mobile)->send($text);
} catch (InvalidMessage $e) {
    // The number, the text, or the template is wrong. No provider was asked.
} catch (SendFailed $e) {
    // No provider sent it. $e->attempts has each one's reason, and trying again is safe.
    // $e->recipient is true when the number doesn't exist or its owner blocked messages like this one.
} catch (SendUnconfirmed $e) {
    // A provider may have sent it. Trying again could send it twice.
}
```


هر درخواست تا ۱۰ ثانیه طول می‌کشد (`PAYAMAK_TIMEOUT`) و هر سرویس جایگزین هم ۱۰ ثانیه‌ی خودش را دارد. پیامی را که صفحه نباید منتظرش بماند در صف بگذارید.

