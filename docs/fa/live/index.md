# قبل از استفاده‌ی واقعی از یک سرویس

تست‌ها با حساب واقعی انجام نشده‌اند، پس اول با هر سرویس یک پیام بفرستید.

1. سرویس واقعی را تنظیم کنید و یک پیام به گوشی خودتان بفرستید، یک بار متن و یک بار هر پترن.
2. همین کار را با `Via`، `via` یا `->via()` برای هر سرویس جایگزین هم بکنید، و اگر تماس صوتی دارید برای آن هم.
3. اگر سرویسی پاسخی داد که پکیج نمی‌شناسد، پاسخ را بدون کلیدتان در [issueها](https://github.com/spirket/laravel-payamak/issues) بنویسید.

نیک اس‌ام‌اس و آموت از همه نامطمئن‌ترند. مستندات نیک اس‌ام‌اس شکل دقیق پاسخ‌ها را نشان نمی‌دهد و مستندات آموت فهرست خطاها و کدهای تحویل را ندارد. پاسخی که پکیج نتواند بخواند «معلوم نیست» حساب می‌شود، نه «ارسال شد».

## محدود کردن درخواست کد

هر کسی می‌تواند با صفحه‌ای که کد ورود می‌فرستد اعتبار شما را خالی کند، کافی است برای شماره‌های زیاد کد بخواهد. پکیج فقط شماره را می‌بیند، پس محدودیت را در برنامه‌ی خودتان بگذارید که می‌داند چه کسی درخواست داده است. لاراول ابزارش را دارد:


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


- محدودیت اول برای کسی است که درخواست می‌دهد و دومی نمی‌گذارد یک شماره پیام زیادی بگیرد. عددهای 30 و 5 را برای برنامه‌ی خودتان تنظیم کنید. در اینترنت موبایل خیلی‌ها یک IP مشترک دارند، پس عدد اول را خیلی کم نگذارید.
- قبل از این، بررسی کنید که شماره به شکل `09121234567` نوشته شده باشد. وگرنه هر شکل نوشتن شماره جدا شمرده می‌شود.
- اگر برنامه پشت load balancer یا CDN است، trusted proxyها را در لاراول تنظیم کنید. بدون آن IP همه یکی است.
- اگر چیزی از این‌ها رد شد، [هشدار کم شدن اعتبار](../reports/#alert) خبرتان می‌کند.

