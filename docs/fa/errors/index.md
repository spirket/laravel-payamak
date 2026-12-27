# مدیریت خطاهای ارسال پیامک

سه نوع خطای ارسال پیام، زمان بی‌خطر بودن تلاش دوباره و کد هر خطا.

ارسال پیام به سه شکل ممکن است خطا بدهد و هر کدام واکنش متفاوتی لازم دارد:

- **نامعتبر:** شماره، متن یا پترن اشتباه است و درخواستی به هیچ سرویسی فرستاده نشده است.
- **ارسال‌نشده:** هیچ سرویسی پیام را ارسال نکرده است. دلیل هر سرویس در خطا آمده و تلاش دوباره بی‌خطر است. اگر `recipient` برابر true باشد، مشکل از شماره است.
- **نامشخص:** ممکن است سرویسی پیام را ارسال کرده باشد. اگر دوباره تلاش کنید، شاید پیام دو بار به گیرنده برسد.


```go
_, err := payamak.To(mobile).Send(ctx, text)
if _, ok := errors.AsType[*payamak.InvalidError](err); ok {
	// شماره، متن یا پترن اشتباه است. درخواستی به هیچ سرویسی فرستاده نشده است.
} else if failed, ok := errors.AsType[*payamak.FailedError](err); ok && failed.Recipient {
	// شماره وجود ندارد یا صاحب آن این نوع پیام را بسته است.
} else if ok {
	// هیچ سرویسی آن را ارسال نکرد. دلیل هر کدام در failed.Attempts است و تلاش دوباره بی‌خطر است.
} else if _, ok := errors.AsType[*payamak.UnconfirmedError](err); ok {
	// ممکن است سرویسی آن را ارسال کرده باشد. با تلاش دوباره شاید دو بار ارسال شود.
}
```

```rust
use laravel_payamak::Error;

match laravel_payamak::to(mobile).send(text).await {
    Ok(receipt) => println!("sent by {}", receipt.provider),
    // شماره، متن یا پترن اشتباه است. درخواستی به هیچ سرویسی فرستاده نشده است.
    Err(Error::Invalid(reason)) => println!("{reason}"),
    // شماره وجود ندارد یا صاحب آن این نوع پیام را بسته است.
    Err(Error::Failed { recipient: true, .. }) => println!("check the number"),
    // هیچ سرویسی آن را ارسال نکرد. هر تلاش یک دلیل دارد و تلاش دوباره بی‌خطر است.
    Err(Error::Failed { attempts, .. }) => println!("{attempts:?}"),
    // ممکن است سرویسی آن را ارسال کرده باشد. با تلاش دوباره شاید دو بار ارسال شود.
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
    // شماره، متن یا پترن اشتباه است. درخواستی به هیچ سرویسی فرستاده نشده است.
} catch (SendFailed $e) {
    // هیچ سرویسی آن را ارسال نکرد. دلیل هر کدام در $e->attempts است و تلاش دوباره بی‌خطر است.
    // اگر شماره وجود نداشته باشد یا صاحب آن این نوع پیام را بسته باشد، $e->recipient برابر true است.
} catch (SendUnconfirmed $e) {
    // ممکن است سرویسی آن را ارسال کرده باشد. با تلاش دوباره شاید دو بار ارسال شود.
}
```


هر درخواست حداکثر ۱۰ ثانیه طول می‌کشد و می‌توانید آن را با `PAYAMAK_TIMEOUT` تغییر دهید. با جایگزین خودکار، هر سرویس ۱۰ ثانیه‌ی جداگانه دارد. پیام‌هایی را که صفحه نباید منتظر آن‌ها بماند، در صف بگذارید.

## کدهای خطا

هر تلاش یک `reason` دارد که متن خود سرویس و برای خواندن انسان است. برای متن‌ها و هشدارهای خودتان از `failure` استفاده کنید:

| کد | معنی |
| --- | --- |
| `unreachable` | سرویس در دسترس نبود، یا اعلام کرد که قطع یا شلوغ است |
| `rate_limited` | تعداد درخواست‌ها یا پیام‌ها بیش از حد مجاز است |
| `no_credit` | اعتبار حساب کافی نیست |
| `invalid_key` | کلید، نام کاربری یا رمز اشتباه است |
| `template_missing` | سرویس این پترن را ندارد یا آن را تایید نکرده است |
| `refused` | مشکل از شماره است |
| `no_answer` | پاسخ نرسید یا خوانده نشد، پس ممکن است پیام ارسال شده باشد |
| `rejected` | دلیل دیگر، مانند خط فرستنده‌ی اشتباه. `reason` آن را مشخص می‌کند |

برای نمونه، می‌توانید حسابی را که اعتبار ندارد گزارش کنید:


```go
for _, attempt := range failed.Attempts {
	if attempt.Failure == payamak.FailureNoCredit {
		slog.ErrorContext(ctx, "Charge the account.", "provider", attempt.Provider)
	}
}
```

```rust
for attempt in &attempts {
    if attempt.failure == Failure::NoCredit {
        println!("charge the account at {}", attempt.provider);
    }
    // مقدار attempt.failure.as_str() برابر "no_credit" است، مثلاً برای کلید فایل ترجمه.
}
```

```php
use Negahi\Payamak\Failure;

foreach ($e->attempts as $attempt) {
    if ($attempt->failure === Failure::NoCredit) {
        Log::error('Charge the account.', ['provider' => $attempt->provider]);
    }
    // مقدار $attempt->failure->value برابر "no_credit" است، مثلاً برای کلید فایل ترجمه.
}
```


این کدها بر اساس مستندات هر سرویس هستند. اگر سرویسی برای مشکلی مانند نداشتن اعتبار کد جداگانه‌ای نداشته باشد، `rejected` می‌گیرید.

وقتی پیام با جایگزین خودکار ارسال شود، خطایی نمی‌گیرید. ایونت [`MessageSent`](../events/index.md) تلاش‌های ناموفق قبلی را دارد، بنابراین همچنان می‌توانید حساب بدون اعتبار را پیدا کنید.

