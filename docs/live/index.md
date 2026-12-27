# Prepare Laravel Payamak for production

What to check before you send messages to real users, and how to limit login codes.

Before you send messages to real users:

1. Set the real provider, and send a message to your own phone: one text, and each template.
2. Do the same with each failover provider, with `Via`, `via`, or `->via()`. If you use voice calls, test one with each provider too.
3. Turn on [low-credit alerts](../reports/#alert).
4. Limit how often a person can ask for a login code, as below.

If a provider gives an answer that the package can't read, the message counts as unconfirmed. Please [open an issue](https://github.com/spirket/laravel-payamak/issues) with the answer, but without your key.

## Rate limiting login codes

Anyone can empty your account by asking for codes for many numbers. The package sees only the number, so your application must set the limit, with Laravel's rate limiter:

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

- The first limit is for the person who asks, and the second one protects the owner of a number. Change 30 and 5 to values that fit your application. Many people on a mobile network share one IP address, so don't make the first limit too small.
- Convert the number to the form `09121234567` before you check the limit. Otherwise, each way of writing it has its own count.
- Behind a load balancer or a CDN, configure Laravel's trusted proxies. Otherwise, every visitor has the same IP address.

