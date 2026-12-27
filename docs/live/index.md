# Before you go live with a provider

The tests used no real account, so send one message through each provider first.

1. Set the real provider, and send one message to your own phone, as text and with each template.
2. Do the same with each failover provider, with `Via`, `via`, or `->via()`, and with a voice call if you use them.
3. If a provider answers something that this package doesn't know, [open an issue](https://github.com/spirket/laravel-payamak/issues) with the answer, without your key.

NikSMS and Amoot are the least certain: NikSMS doesn't document the exact shape of its answers, and Amoot doesn't list its errors or its delivery codes. An answer that the package can't read counts as unconfirmed, not as sent.

## Limit who can ask for a code

Anyone can use a page that sends login codes to empty your account, by asking for codes for many numbers. The package sees only the number, so put the limit in your application, which also knows who is asking. Laravel has what you need:

```go
// In the handler that sends the code:
if _, err := rate.Attempt(r, "code:ip:"+r.IPNetwork(), rate.PerHour(30)); err != nil {
	return web.Fail(err)
}
if _, err := rate.Attempt(r, "code:mobile:"+mobile, rate.PerHour(5)); err != nil {
	return web.Fail(err)
}
_, err := payamak.To(mobile).Template(r, "login", payamak.Vars{"code": code})
```

```rust
// In the handler that sends the code:
use laravel::rate_limit::{self, Limit};

rate_limit::attempt(&format!("code:ip:{}", request.ip_network()), Limit::per_hour(30)).await??;
rate_limit::attempt(&format!("code:mobile:{mobile}"), Limit::per_hour(5)).await??;
laravel_payamak::to(mobile).template("login", [("code", code)]).await?;
```

```php
// In the controller that sends the code:
use Illuminate\Support\Facades\RateLimiter;

abort_unless(RateLimiter::attempt('code:ip:'.$request->ip(), 30, fn () => true, 3600), 429);
abort_unless(RateLimiter::attempt("code:mobile:$mobile", 5, fn () => true, 3600), 429);
Payamak::to($mobile)->template('login', ['code' => $code]);
```

- The first limit is for the person who asks, and the second one keeps a number from getting too many messages. Change 30 and 5 to what fits your application. Many people can share one IP address on a mobile network, so don't make the first one too small.
- Check that the number is written as `09121234567` before this. Otherwise, each way of writing it has its own count.
- Behind a load balancer or a CDN, set your trusted proxies in Laravel. Without them, everyone has the same IP address.
- [An alert when the credit is low](../reports/#alert) tells you when something gets past these.

