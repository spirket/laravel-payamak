# laravel-payamak

Text messages and voice calls for [Laravel Rust](https://github.com/laravel/rust-framework) through Kavenegar, sms.ir, Melipayamak, Farapayamak, FarazSMS, Payam Resan, NikSMS, Ghasedak, Magfa, IPPanel, Asanak, Amoot, MsgWay, Najva, Mediana, and Raygan SMS, with failover and a fake provider for development.

```rust,no_run
# async fn example() -> laravel::Result<()> {
let receipt = laravel_payamak::to("09121234567").send("سفارش شما ارسال شد.").await?;

laravel_payamak::to("09121234567").template("login", [("code", 4821)]).await?;
# Ok(())
# }
```

Add [`PayamakServiceProvider`](https://docs.rs/laravel-payamak/latest/laravel_payamak/struct.PayamakServiceProvider.html) to the application's providers, and choose the provider in `.env`:

```ini
PAYAMAK_PROVIDER=kavenegar
PAYAMAK_FAILOVER=smsir
KAVENEGAR_API_KEY=your-key
SMSIR_API_KEY=your-key
SMSIR_SENDER=30007732
```

Without them the provider is `fake`, which sends nothing and writes the messages to the log. The accounts can also come from your database, with `with_accounts`.

The [guide](https://github.com/spirket/laravel-payamak#readme) has the templates, failover, notifications, tests, and settings, for Laravel Go and Laravel for PHP too.

A [Spirket](https://spirket.github.io) package, made by [Morteza Negahi](https://github.com/m-negahi). [MIT](https://github.com/spirket/laravel-payamak/blob/main/LICENSE).
