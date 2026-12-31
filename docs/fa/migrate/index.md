# مهاجرت از kavenegar/laravel به Laravel Payamak

کد لاراول خود را از پکیج kavenegar/laravel منتقل کنید: کلید API، ارسال پیامک، پترن‌های VerifyLookup و نوتیفیکیشن‌ها.

اگر برنامه‌ی شما پیامک را با `kavenegar/laravel` می‌فرستد، حساب کاوه‌نگار، خط و پترن‌های پنل شما همان می‌ماند و فقط کد تغییر می‌کند. هر دو پکیج هم‌زمان نصب می‌شوند، پس می‌توانید پیام‌ها را یکی‌یکی منتقل کنید.

## انتقال کلید

این پکیج را نصب کنید و کلید را از `config/kavenegar.php` به `.env` ببرید. خط فرستنده که پیش‌تر در هر فراخوانی می‌نوشتید، حالا یک تنظیم است:


```ini
PAYAMAK_PROVIDER=kavenegar
KAVENEGAR_API_KEY=your-key
KAVENEGAR_SENDER=2000500666
```


## تغییر کد ارسال


```php
// قبل
use Kavenegar\Exceptions\ApiException;
use Kavenegar\Exceptions\HttpException;

try {
    $result = Kavenegar::Send('2000500666', '09121234567', 'سفارش شما ارسال شد.');
    $id = $result[0]->messageid;
} catch (ApiException|HttpException $e) {
    report($e);
}
```

```php
// بعد
use Negahi\Payamak\Exceptions\SendFailed;
use Negahi\Payamak\Exceptions\SendUnconfirmed;
use Negahi\Payamak\Facades\Payamak;

try {
    $receipt = Payamak::to('09121234567')->send('سفارش شما ارسال شد.');
    $id = $receipt->id;
} catch (SendFailed $e) {
    report($e); // ارسال نشده است و تلاش دوباره خطری ندارد.
} catch (SendUnconfirmed $e) {
    report($e); // شاید ارسال شده باشد و با تلاش دوباره، پیام دو بار برسد.
}
```


به جای آرایه‌ای از شماره‌ها از [`sendEach`](../send/#many) استفاده کنید که برای هر شماره یک نتیجه برمی‌گرداند. این پکیج فقط به شماره‌های موبایل ایران پیام می‌فرستد.

## تغییر پترن‌ها

پترن‌های کاوه‌نگار در پنل آن می‌مانند. در `config/payamak.php` برای هر کدام یک نام دلخواه بگذارید و توکن هر مقدار را مشخص کنید. اگر این فایل را ندارید، `php artisan vendor:publish --tag=payamak-config` را اجرا کنید:


```php
// config/payamak.php
'templates' => [
    'login' => [
        'kavenegar' => ['id' => 'login-code', 'params' => ['token=code']],
    ],
    'order' => [
        'kavenegar' => ['id' => 'order-sent', 'params' => ['token=number', 'token10=name']],
    ],
],
```

```php
// قبل
Kavenegar::VerifyLookup($mobile, '4821', null, null, 'login-code');

// بعد
Payamak::to($mobile)->template('login', ['code' => 4821]);
```


اگر نوع پیام را `call` گذاشته بودید، به جای `template` از [`callTemplate`](../calls/index.md) استفاده کنید.

## تغییر نوتیفیکیشن‌ها

| `kavenegar/laravel` | این پکیج |
| --- | --- |
| نوتیفیکیشنی که از `KavenegarBaseNotification` ارث می‌برد | نوتیفیکیشن معمولی لاراول با `['payamak']` در `via` |
| `toKavenegar()` | `toPayamak()` |
| `(new KavenegarMessage('...'))` | `Message::text('...')` |
| `->verifyLookup('order-sent', [...])` | `Message::template('order', [...])` |
| `routeNotificationForKavenegar()` | `routeNotificationForPayamak()` |

نمونه‌ی کامل در بخش [نوتیفیکیشن و صف](../notifications/index.md) آمده است.

## پس از انتقال

وقتی دیگر هیچ کدی از پکیج قبلی استفاده نمی‌کند، `composer remove kavenegar/laravel` را اجرا کنید. پس از آن این امکانات بدون تغییر در کد ارسال در دسترس شما هستند:

- یک سرویس دوم به [جایگزین خودکار](../failover/index.md) اضافه کنید تا اگر کاوه‌نگار پیامی را رد کرد، از طریق آن ارسال شود.
- در تست‌ها از [سرویس fake](../tests/index.md) استفاده کنید تا هیچ پیامی ارسال نشود.

