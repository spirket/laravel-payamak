---
name: laravel-payamak
description: Send text messages (SMS, payamak) and login codes to Iranian numbers in Laravel Go, Laravel Rust, or Laravel PHP with spirket/laravel-payamak, through Kavenegar, sms.ir, Melipayamak, Farapayamak, FarazSMS, Payam Resan, NikSMS, Ghasedak, Magfa, IPPanel, Asanak, Amoot, MsgWay, Najva, Mediana, or Raygan SMS. Use for sending, failover, templates, notifications, and tests of text messages.
---

# Iranian text messages

- Send with `payamak.To(number).Send(ctx, text)` (Go), `laravel_payamak::to(number).send(text).await?` (Rust), or `Payamak::to($number)->send($text)` (PHP). One message goes to one Iranian mobile number, typed in any way.
- Send login codes as a template: `.Template(ctx, "login", payamak.Vars{"code": code})`, `.template("login", [("code", code)])`, or `->template('login', ['code' => $code])`. The name is a key of the `Templates` settings, with a version for each provider.
- Kavenegar, Melipayamak, Farapayamak, Payam Resan, Amoot, MsgWay, and Najva get a template's values by order, so a template with two or more variables needs `params` for them.
- Kavenegar takes a value with spaces, such as a name, only in `%token10` (five spaces) and `%token20` (eight): write `token10=name` in `params`. Najva is the same with four and eight. sms.ir takes 25 characters in a value. Melipayamak and Farapayamak refuse links and `;`, and Amoot refuses `,`.
- NikSMS, Magfa, and Raygan SMS have no templates here, so give them a `text`. MsgWay sends only templates.
- `PAYAMAK_PROVIDER` is the provider and `PAYAMAK_FAILOVER` lists the next ones. The default provider is `fake`: it sends nothing, and shows messages at `/payamak` when `APP_ENV` is `local`.
- Don't send again after `UnconfirmedError`, `Error::Unconfirmed`, or `SendUnconfirmed`: the message may have arrived. Turn on `AllowDuplicates`, `allow_duplicates(true)`, or `allowDuplicates()` only for messages that can arrive twice, such as login codes.
- Queue messages as notifications: `payamak.Message` in `Channels` (Go), `#[via(Payamak)]` with `Receives<Payamak>` (Rust), or the `payamak` channel with `toPayamak()` and `routeNotificationForPayamak()` (PHP).
- In tests use `payamaktest.New(t, client)`, `laravel_payamak::fake().await`, or `Payamak::fake()`. `Fail`, `Refuse`, and `LoseAnswer` make a provider have a problem.
- Keep `PAYAMAK_INBOX` off on a public server, because the page shows login codes without a login.
