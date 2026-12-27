# تست پیامک در لاراول

پیام‌های ارسال‌شده‌ی برنامه را بررسی کنید و در تست، یک سرویس را وادار به خطا کنید.

## بررسی ارسال پیام

در تست، سرویس‌ها را با fake جایگزین کنید. هیچ درخواستی فرستاده نمی‌شود و می‌توانید بررسی کنید برنامه چه پیامی ارسال کرده است:


```go
// tests/feature/orders_test.go
func TestAnOrderSendsAMessage(t *testing.T) {
	client := laraveltest.New(t, bootstrap.Options())
	sms := payamaktest.New(t, client)

	client.Post("/orders", order).AssertOK()

	sms.AssertSentCount(1)
	sms.AssertSent(func(sent payamaktest.Sent) bool {
		return sent.To == "09121234567" && sent.Message.Template == "order"
	})
}
```

```rust
// tests/orders.rs
use laravel::testing::prelude::*;

#[laravel::test]
async fn an_order_sends_a_message(app: Application) {
    let sms = laravel_payamak::fake().await;

    app.post("/orders").await.assert_ok();

    sms.assert_sent_count(1)
        .assert_sent(|sent| sent.to == "09121234567" && sent.message.template.as_deref() == Some("order"));
}
```

```php
// tests/Feature/OrdersTest.php
use Negahi\Payamak\Facades\Payamak;
use Negahi\Payamak\Testing\SentMessage;

public function test_an_order_sends_a_message(): void
{
    $sms = Payamak::fake();

    $this->post('/orders', $order)->assertOk();

    $sms->assertSentCount(1)
        ->assertSent(fn (SentMessage $sent) => $sent->to === '09121234567' && $sent->message->template === 'order');
}
```


شماره یا پترن اشتباه، مانند محیط واقعی خطا می‌دهد. در Go پکیج `github.com/spirket/laravel-payamak/payamaktest` را import کنید.

## تست جایگزین خودکار

می‌توانید یک سرویس را وادار به خطا کنید تا ادامه‌ی کار برنامه را بررسی کنید:

| Go | Rust | PHP | نتیجه |
| --- | --- | --- | --- |
| `sms.Fail("kavenegar")` | `sms.fail_at("kavenegar")` | `$sms->fail('kavenegar')` | کاوه‌نگار پیام را رد می‌کند و نوبت سرویس بعدی می‌شود |
| `sms.FailWith(payamak.FailureNoCredit, "kavenegar")` | `sms.fail_at_with("kavenegar", Failure::NoCredit)` | `$sms->failWith(Failure::NoCredit, 'kavenegar')` | همان، با [کد یک خطا](../errors/#codes) |
| `sms.Refuse("kavenegar")` | `sms.refuse_at("kavenegar")` | `$sms->refuse('kavenegar')` | کاوه‌نگار می‌گوید مشکل از شماره است |
| `sms.LoseAnswer("kavenegar")` | `sms.lose_answer_at("kavenegar")` | `$sms->loseAnswer('kavenegar')` | پاسخ کاوه‌نگار نمی‌رسد |
| `sms.Fail()` | `sms.fail()` | `$sms->fail()` | همه‌ی سرویس‌ها خطا می‌دهند. متدهای بالا هم بدون نام سرویس، روی همه اعمال می‌شوند |
| `sms.Work()` | `sms.work()` | `$sms->work()` | همه‌ی سرویس‌ها دوباره کار می‌کنند |

## بررسی پیام‌ها

| Go | Rust | PHP | نتیجه |
| --- | --- | --- | --- |
| `sms.Sent()` | `sms.sent()` | `$sms->sent()` | پیام‌ها، همراه با سرویس هر کدام |
| `sms.AssertNothingSent()` | `sms.assert_nothing_sent()` | `$sms->assertNothingSent()` | اگر پیامی ارسال شده باشد تست خطا می‌دهد |

