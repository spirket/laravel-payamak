# جایگزین خودکار بین سرویس‌های پیامک

اگر سرویسی پیام را رد کند یا قطع باشد، سرویس بعدی آن را می‌فرستد. پیامی که شاید ارسال شده باشد دوباره فرستاده نمی‌شود.

تا وقتی سرویس‌های بعدی را ننویسید، خاموش است:


```ini
# .env
PAYAMAK_PROVIDER=kavenegar
PAYAMAK_FAILOVER=smsir,melipayamak
```


هر پیام اول به کاوه‌نگار می‌رود. ادامه‌ی کار به پاسخ آن بستگی دارد:

| چه شد | مثال | پکیج چه می‌کند |
| --- | --- | --- |
| سرویس پیام را رد کرد | اعتبار ندارید، کلید اشتباه است، درخواست زیاد است | سراغ سرویس بعدی می‌رود |
| اتصال برقرار نشد | سرویس قطع است یا آدرسش پیدا نمی‌شود | سراغ سرویس بعدی می‌رود |
| مشکل از شماره است | شماره اشتباه است یا در لیست سیاه است | متوقف می‌شود، چون هیچ سرویسی نباید آن را بفرستد |
| پاسخ نرسید | تایم‌اوت، HTTP 500 | اگر بشود، وضعیت پیام را از سرویس می‌پرسد. اگر نشود متوقف می‌شود تا کسی پیام را دو بار نگیرد |

وقتی پاسخ نرسد، کاوه‌نگار (برای متن) و فراز اس‌ام‌اس پیام تکراری را می‌شناسند و پیام‌رسان، قاصدک و مگفا درخواستی برای پیدا کردن پیام دارند. بقیه‌ی سرویس‌ها این امکان را ندارند.

کد ورود فرق دارد: دو بار رسیدنش بهتر از نرسیدن است. این را برای یک پیام مثل نمونه‌ی زیر روشن کنید، یا برای همه‌ی پیام‌ها با `PAYAMAK_ALLOW_DUPLICATES=true`.


```go
payamak.To(mobile).Via(payamak.SMSIR).Send(ctx, text)                          // sms.ir first
payamak.To(mobile).Failover(payamak.SMSIR, payamak.NikSMS).Send(ctx, text)     // then these two
payamak.To(mobile).Failover().Send(ctx, text)                                  // no failover
payamak.To(mobile).AllowDuplicates(true).Template(ctx, "login", vars)          // go on after a lost answer too
```

```rust
use laravel_payamak::to;

to(mobile).via("smsir").send(text).await?;                               // sms.ir first
to(mobile).failover(["smsir", "niksms"]).send(text).await?;              // then these two
to(mobile).without_failover().send(text).await?;                         // no failover
to(mobile).allow_duplicates(true).template("login", vars).await?;        // go on after a lost answer too
```

```php
Payamak::to($mobile)->via('smsir')->send($text);                      // sms.ir first
Payamak::to($mobile)->failover('smsir', 'niksms')->send($text);       // then these two
Payamak::to($mobile)->failover()->send($text);                        // no failover
Payamak::to($mobile)->allowDuplicates()->template('login', $vars);    // go on after a lost answer too
```


این خط‌ها به ترتیب: اول با sms.ir بفرست، بعد از سرویس اصلی سراغ این دو برو، جایگزین خودکار را خاموش کن، و بعد از پاسخِ نرسیده هم ادامه بده.

پترن فقط از سرویس‌هایی می‌رود که نسخه‌ای از آن دارند، پس برای هر سرویس جایگزین هم یک نسخه بگذارید. هر سرویسی که خطا بدهد با دلیل و [کدش](../errors/#codes) و بدون شماره‌ی گیرنده در لاگ می‌آید.

