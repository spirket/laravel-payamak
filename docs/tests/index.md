# Test text messages in Laravel

Check what your application sent, and make a provider fail in a test.

## Asserting that a message was sent

In a test, replace the providers with the fake. It makes no request, and you can check what your application sent:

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

A wrong number or template still fails, as in production. In Go, import `github.com/spirket/laravel-payamak/payamaktest`.

## Testing failover

You may make one provider fail, to test what your application does next:

| Go | Rust | PHP | Result |
| --- | --- | --- | --- |
| `sms.Fail("kavenegar")` | `sms.fail_at("kavenegar")` | `$sms->fail('kavenegar')` | Kavenegar refuses messages, and failover goes on |
| `sms.FailWith(payamak.FailureNoCredit, "kavenegar")` | `sms.fail_at_with("kavenegar", Failure::NoCredit)` | `$sms->failWith(Failure::NoCredit, 'kavenegar')` | The same, with [the code of a failure](../errors/#codes) |
| `sms.Refuse("kavenegar")` | `sms.refuse_at("kavenegar")` | `$sms->refuse('kavenegar')` | Kavenegar says that the number is the problem |
| `sms.LoseAnswer("kavenegar")` | `sms.lose_answer_at("kavenegar")` | `$sms->loseAnswer('kavenegar')` | Kavenegar's answer never comes |
| `sms.Fail()` | `sms.fail()` | `$sms->fail()` | Every provider fails. The methods above work this way too |
| `sms.Work()` | `sms.work()` | `$sms->work()` | Every provider works again |

## Inspecting the messages

| Go | Rust | PHP | Result |
| --- | --- | --- | --- |
| `sms.Sent()` | `sms.sent()` | `$sms->sent()` | The messages, with the provider of each |
| `sms.AssertNothingSent()` | `sms.assert_nothing_sent()` | `$sms->assertNothingSent()` | Fails the test if a message was sent |

