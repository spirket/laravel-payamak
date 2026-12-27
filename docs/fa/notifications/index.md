# نوتیفیکیشن پیامکی و صف در لاراول

پیامک را به شکل نوتیفیکیشن بفرستید، همان لحظه یا از صف.

## شماره‌ی کاربر

اول بگویید شماره‌ی کاربر کجاست:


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

بعد نوتیفیکیشن را بنویسید:


```go
// notifications/order_sent.go
type OrderSent struct {
	Number string
}

func (n OrderSent) Messages(ctx context.Context, user models.User) (notification.Messages, error) {
	return notification.Messages{Channels: []any{
		payamak.Message{Text: "سفارش " + n.Number + " ارسال شد."},
		// Or a template: payamak.Message{Template: "order", Vars: payamak.Vars{"number": n.Number}}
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
        // Or a template: Message::template("order", [("number", &self.number)])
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
        // Or a template: Message::template('order', ['number' => $this->number])
        return Message::text("سفارش {$this->number} ارسال شد.");
    }
}
```


## فرستادن نوتیفیکیشن

و آن را بفرستید:


```go
err := notification.Queue(ctx, notifications.OrderSent{Number: "1405"}, user)
```

```rust
laravel::notification::to(&user).queue(OrderSent { number: "1405".into() }).await?;
```

```php
$user->notify(new OrderSent('1405'));
```


## صف و قانون‌های دیگر

- برای ارسال بدون صف، در Go از `notification.Send` و در Rust از `.send()` استفاده کنید و در PHP `ShouldQueue` را بردارید.
- کاربری که شماره ندارد رد می‌شود.
- در PHP می‌توانید بدون کاربر هم به یک شماره بفرستید: `Notification::route('payamak', '09121234567')->notify(...)`.
- صف بعد از خطایی که تکرارش مشکلی ندارد دوباره تلاش می‌کند. وقتی پاسخ نرسیده باشد دوباره تلاش نمی‌کند. PHP در این حالت خطا را گزارش می‌کند و کار را تمام می‌کند.

