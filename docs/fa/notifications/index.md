# نوتیفیکیشن پیامکی و صف در لاراول

پیامک را با نوتیفیکیشن‌های لاراول ارسال کنید، همان لحظه یا از صف.

پکیج کانال `payamak` را به نوتیفیکیشن‌های لاراول اضافه می‌کند تا بتوانید پیامک را از داخل صف ارسال کنید.

## شماره‌ی کاربر

ابتدا مشخص کنید که کانال، شماره‌ی کاربر را از کجا بخواند:


```go
// models/user.go
func (u User) SMSNumber() string {
	return u.Mobile
}
```

```rust
// src/models/user.rs
use laravel::notification::Receives;
use laravel_payamak::Payamak;

impl Receives<Payamak> for User {
    fn route(&self) -> Option<String> {
        self.mobile.clone()
    }
}
```

```php
// app/Models/User.php
public function routeNotificationForPayamak(): ?string
{
    return $this->mobile;
}
```


## نوشتن نوتیفیکیشن

سپس در نوتیفیکیشن یک متن یا پترن برگردانید:


```go
// notifications/order_sent.go
type OrderSent struct {
	Number string
}

func (n OrderSent) Messages(ctx context.Context, user models.User) (notification.Messages, error) {
	return notification.Messages{Channels: []any{
		payamak.Message{Text: "سفارش " + n.Number + " ارسال شد."},
		// یا یک پترن: payamak.Message{Template: "order", Vars: payamak.Vars{"number": n.Number}}
	}}, nil
}
```

```rust
// src/notifications.rs
use laravel_payamak::{Message, Payamak};
use serde::{Deserialize, Serialize};

use crate::models::User;

#[derive(Clone, Serialize, Deserialize)]
pub struct OrderSent {
    pub number: String,
}

#[laravel::notification]
impl OrderSent {
    #[via(Payamak)]
    fn payamak(&self, _user: &User) -> Message {
        // یا یک پترن: Message::template("order", [("number", &self.number)])
        Message::text(format!("سفارش {} ارسال شد.", self.number))
    }
}
```

```php
// app/Notifications/OrderSent.php
namespace App\Notifications;

use Illuminate\Bus\Queueable;
use Illuminate\Contracts\Queue\ShouldQueue;
use Illuminate\Notifications\Notification;
use Negahi\Payamak\Message;

class OrderSent extends Notification implements ShouldQueue
{
    use Queueable;

    public function __construct(private string $number) {}

    public function via(object $notifiable): array
    {
        return ['payamak'];
    }

    public function toPayamak(object $notifiable): Message
    {
        // یا یک پترن: Message::template('order', ['number' => $this->number])
        return Message::text("سفارش {$this->number} ارسال شد.");
    }
}
```


## ارسال نوتیفیکیشن

آن را مانند هر نوتیفیکیشن دیگری ارسال کنید:


```go
err := notification.Queue(ctx, notifications.OrderSent{Number: "1405"}, user)
```

```rust
laravel::notification::to(&user).queue(OrderSent { number: "1405".into() }).await?;
```

```php
$user->notify(new OrderSent('1405'));
```


## رفتار صف

- برای ارسال بدون صف، در Go از `notification.Send` و در Rust از `.send()` استفاده کنید. در PHP عبارت `ShouldQueue` را از کلاس بردارید.
- برای کاربری که شماره ندارد چیزی ارسال نمی‌شود.
- در PHP می‌توانید به شماره‌ای که کاربر ندارد هم ارسال کنید: `Notification::route('payamak', '09121234567')->notify(...)`.
- صف فقط بعد از خطایی که تکرارش بی‌خطر است دوباره تلاش می‌کند. وقتی پاسخ نرسیده باشد دوباره تلاش نمی‌کند، و PHP خطا را گزارش می‌کند و job را پایان می‌دهد.

