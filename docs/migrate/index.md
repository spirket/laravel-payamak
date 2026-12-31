# Migrate from kavenegar/laravel to Laravel Payamak

Move a Laravel application from the kavenegar/laravel package: the API key, messages, verify lookup templates, and notifications.

If your application sends its messages through `kavenegar/laravel`, you can keep your Kavenegar account, your line, and the templates in its panel. Only the code changes. Both packages can be installed together, so you can move one message at a time.

## Moving the key

Install this package, and copy the key from `config/kavenegar.php` to `.env`. The sender that you gave to each call is now a setting:

```ini
PAYAMAK_PROVIDER=kavenegar
KAVENEGAR_API_KEY=your-key
KAVENEGAR_SENDER=2000500666
```

## Changing the send

```php
// Before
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
// After
use Negahi\Payamak\Exceptions\SendFailed;
use Negahi\Payamak\Exceptions\SendUnconfirmed;
use Negahi\Payamak\Facades\Payamak;

try {
    $receipt = Payamak::to('09121234567')->send('سفارش شما ارسال شد.');
    $id = $receipt->id;
} catch (SendFailed $e) {
    report($e); // It wasn't sent, so trying again is safe.
} catch (SendUnconfirmed $e) {
    report($e); // It may have been sent. Trying again could send it twice.
}
```

An array of numbers becomes [`sendEach`](../send/#many), which gives a result for each number. The package sends only to Iranian mobile numbers.

## Changing the templates

Kavenegar's templates stay in its panel. Give each one a name of your own in `config/payamak.php`, with the token of each value. If you don't have this file yet, run `php artisan vendor:publish --tag=payamak-config`:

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
// Before
Kavenegar::VerifyLookup($mobile, '4821', null, null, 'login-code');

// After
Payamak::to($mobile)->template('login', ['code' => 4821]);
```

If you used `call` as the type, use [`callTemplate`](../calls/index.md) in place of `template`.

## Changing the notifications

| `kavenegar/laravel` | This package |
| --- | --- |
| A notification that extends `KavenegarBaseNotification` | A usual notification of Laravel, with `['payamak']` in `via` |
| `toKavenegar()` | `toPayamak()` |
| `(new KavenegarMessage('...'))` | `Message::text('...')` |
| `->verifyLookup('order-sent', [...])` | `Message::template('order', [...])` |
| `routeNotificationForKavenegar()` | `routeNotificationForPayamak()` |

[Notifications and queues](../notifications/index.md) has a whole example.

## After the move

When no code uses the old package, run `composer remove kavenegar/laravel`. You can then use what needs no change in your code:

- Add a second provider to [failover](../failover/index.md), so that a message goes through it when Kavenegar refuses it.
- Use [the fake provider](../tests/index.md) in tests, so that no message is sent.

