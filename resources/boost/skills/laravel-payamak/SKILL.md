---
name: laravel-payamak
description: Send text messages (SMS, payamak) and login codes to Iranian numbers in Laravel Go, Laravel Rust, or Laravel PHP with spirket/laravel-payamak, through Kavenegar, sms.ir, Melipayamak, Farapayamak, FarazSMS, Payam Resan, NikSMS, Ghasedak, Magfa, IPPanel, Asanak, Amoot, MsgWay, Najva, Mediana, or Raygan SMS. Use for sending, voice calls, failover, templates, notifications, and tests of text messages.
---

# Iranian text messages

- Send with `payamak.To(number).Send(ctx, text)` (Go), `laravel_payamak::to(number).send(text).await?` (Rust), or `Payamak::to($number)->send($text)` (PHP). One message goes to one Iranian mobile number, typed in any way.
- Send login codes as a template: `.Template(ctx, "login", payamak.Vars{"code": code})`, `.template("login", [("code", code)])`, or `->template('login', ['code' => $code])`. The name is a key of the `Templates` settings, with a version for each provider.
- Kavenegar, Melipayamak, Farapayamak, Payam Resan, Amoot, MsgWay, and Najva get a template's values by order, so a template with two or more variables needs `params` for them.
- Kavenegar takes a value with spaces, such as a name, only in `%token10` (five spaces) and `%token20` (eight): write `token10=name` in `params`. Najva is the same with four and eight. sms.ir takes 25 characters in a value. Melipayamak and Farapayamak refuse links and `;`, and Amoot refuses `,`.
- NikSMS, Magfa, and Raygan SMS have no templates here, so give them a `text`. MsgWay sends only templates.
- Templates can come from a table: `cfg.FindTemplate` (Go), `PayamakServiceProvider::new().with_templates(..)` with the `FindTemplate` trait (Rust), or `Payamak::findTemplatesUsing(..)` (PHP). It is asked first, for every message with a template, so cache its answer and remove the key when a row changes. The settings are used when it finds nothing.
- Make a voice call with `.Call(ctx, text)` and `.CallTemplate(ctx, name, vars)` (Go), `.call(text)` and `.call_template(name, vars)` (Rust), or `->call($text)` and `->callTemplate($name, $vars)` (PHP). Kavenegar, Ghasedak, and Melipayamak read any text. FarazSMS, Payam Resan, IPPanel, Asanak, and Mediana read only a code, so their version of the template is the text `{code}`. MsgWay reads only templates. The others have no calls and are skipped.
- Ask what became of a message with `payamak.Status(ctx, receipt)`, `laravel_payamak::status(&receipt).await?`, or `Payamak::status($receipt)`. Read the credit with `Credit`, `credit`, or `Payamak::credit('kavenegar')`, and the messages that people sent with `Received`, `received`, or `Payamak::received('kavenegar')`. Some providers give a received message only once, so store it. NikSMS and Amoot have none of these here, and the guide's table has the rest.
- Send a text later with `.At(time)`, `.at(time)`, or `->at($time)`. Only Kavenegar, sms.ir, Payam Resan, Ghasedak, IPPanel, Najva, and Raygan SMS can, and only for text. The others are skipped. For a template, delay a queued notification.
- `PAYAMAK_PROVIDER` is the provider and `PAYAMAK_FAILOVER` lists the next ones. The default provider is `fake`: it sends nothing, and shows messages at `/payamak` when `APP_ENV` is `local`.
- Don't send again after `UnconfirmedError`, `Error::Unconfirmed`, or `SendUnconfirmed`: the message may have arrived. Turn on `AllowDuplicates`, `allow_duplicates(true)`, or `allowDuplicates()` only for messages that can arrive twice, such as login codes.
- Queue messages as notifications: `payamak.Message` in `Channels` (Go), `#[via(Payamak)]` with `Receives<Payamak>` (Rust), or the `payamak` channel with `toPayamak()` and `routeNotificationForPayamak()` (PHP).
- In tests use `payamaktest.New(t, client)`, `laravel_payamak::fake().await`, or `Payamak::fake()`. `Fail`, `Refuse`, and `LoseAnswer` make a provider have a problem.
- Keep `PAYAMAK_INBOX` off on a public server, because the page shows login codes without a login.
