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


شماره را هر طور بنویسید قبول است: `09121234567`، `+98 912 123 4567`، `00989121234567` یا `۰۹۱۲۱۲۳۴۵۶۷`. فقط شماره‌ی موبایل ایران پشتیبانی می‌شود و هر پیام به یک شماره می‌رود.

