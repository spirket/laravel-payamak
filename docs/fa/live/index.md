# آماده‌سازی Laravel Payamak برای محیط واقعی

مواردی که پیش از ارسال پیام به کاربران واقعی بررسی می‌کنید، و محدود کردن کد ورود.

پیش از ارسال پیام به کاربران واقعی:

1. سرویس واقعی را تنظیم کنید و یک متن و همه‌ی پترن‌ها را به گوشی خودتان ارسال کنید.
2. همین کار را با `Via`، `via` یا `->via()` برای هر سرویس جایگزین انجام دهید. اگر از تماس صوتی استفاده می‌کنید، آن را هم با هر سرویس امتحان کنید.
3. [هشدار کمبود اعتبار](../reports/#alert) را روشن کنید.
4. تعداد درخواست کد ورود را مطابق بخش زیر محدود کنید.

اگر سرویسی پاسخی بدهد که پکیج نتواند بخواند، نتیجه‌ی پیام «نامشخص» است. لطفاً آن پاسخ را بدون کلیدتان در [issueهای پروژه](https://github.com/spirket/laravel-payamak/issues) گزارش کنید.

## محدود کردن درخواست کد ورود

هر کسی می‌تواند با درخواست کد برای شماره‌های زیاد، اعتبار حساب شما را خالی کند. پکیج فقط شماره را می‌بیند، بنابراین محدودیت را باید برنامه‌ی شما با rate limiter لاراول اعمال کند:


```go
// در handlerای که کد را ارسال می‌کند:
if _, err := rate.Attempt(r, "code:ip:"+r.IPNetwork(), rate.PerHour(30)); err != nil {
	return web.Fail(err)
}
if _, err := rate.Attempt(r, "code:mobile:"+mobile, rate.PerHour(5)); err != nil {
	return web.Fail(err)
}
_, err := payamak.To(mobile).Template(r, "login", payamak.Vars{"code": code})
```

```rust
// در handlerای که کد را ارسال می‌کند:
use laravel::rate_limit::{self, Limit};

rate_limit::attempt(&format!("code:ip:{}", request.ip_network()), Limit::per_hour(30)).await??;
rate_limit::attempt(&format!("code:mobile:{mobile}"), Limit::per_hour(5)).await??;
laravel_payamak::to(mobile).template("login", [("code", code)]).await?;
```

```php
// در کنترلری که کد را ارسال می‌کند:
use Illuminate\Support\Facades\RateLimiter;

abort_unless(RateLimiter::attempt('code:ip:'.$request->ip(), 30, fn () => true, 3600), 429);
abort_unless(RateLimiter::attempt("code:mobile:$mobile", 5, fn () => true, 3600), 429);
Payamak::to($mobile)->template('login', ['code' => $code]);
```


- محدودیت اول برای کسی است که درخواست می‌دهد و محدودیت دوم از صاحب شماره محافظت می‌کند. عددهای 30 و 5 را متناسب با برنامه‌ی خود تغییر دهید. در اینترنت موبایل، افراد زیادی یک IP مشترک دارند، پس محدودیت اول را خیلی کم نگذارید.
- پیش از بررسی محدودیت، شماره را به شکل `09121234567` تبدیل کنید. در غیر این صورت، هر شکل نوشتن شماره جداگانه شمرده می‌شود.
- اگر برنامه پشت load balancer یا CDN است، trusted proxyهای لاراول را تنظیم کنید. در غیر این صورت، IP همه‌ی کاربران یکسان دیده می‌شود.

