# نوتیفیکیشن پیامکی و صف در لاراول

پیامک را به شکل نوتیفیکیشن بفرستید، همان لحظه یا از صف.


```go
func (u User) SMSNumber() string { return u.Mobile }

type OrderSent struct{ Number string }

func (n OrderSent) Messages(ctx context.Context, user User) (notification.Messages, error) {
	return notification.Messages{Channels: []any{
		payamak.Message{Text: "سفارش " + n.Number + " ارسال شد."},
		// Or a template: payamak.Message{Template: "order", Vars: payamak.Vars{"number": n.Number}}
	}}, nil
}

err := notification.Queue(ctx, OrderSent{Number: "1405"}, user)
```

```rust
use laravel::notification::{self, Receives};
use laravel_payamak::{Message, Payamak};
use serde::{Deserialize, Serialize};

impl Receives<Payamak> for User {
    fn route(&self) -> Option<String> {
        self.mobile.clone()
    }
}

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

notification::to(&user).queue(OrderSent { number: "1405".into() }).await?;
```

```php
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

// In the User model:
public function routeNotificationForPayamak(): ?string
{
    return $this->mobile;
}

$user->notify(new OrderSent('1405'));
```


- برای ارسال بدون صف، در Go از `notification.Send` و در Rust از `.send()` استفاده کنید و در PHP `ShouldQueue` را بردارید.
- کاربری که شماره ندارد رد می‌شود.
- در PHP می‌توانید بدون کاربر هم به یک شماره بفرستید: `Notification::route('payamak', '09121234567')->notify(...)`.
- صف بعد از خطایی که تکرارش مشکلی ندارد دوباره تلاش می‌کند. وقتی پاسخ نرسیده باشد دوباره تلاش نمی‌کند. PHP در این حالت خطا را گزارش می‌کند و کار را تمام می‌کند.

