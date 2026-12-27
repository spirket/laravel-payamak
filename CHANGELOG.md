# Changelog

## 0.4.1

- Credit and delivery reports through NikSMS and Amoot, and received messages through Amoot. Every provider now tells its credit. NikSMS and Amoot don't document all of these answers, so try them with your account first.
- The guide shows how to limit who can ask for a login code.

NikSMS's `URL` setting is now the address without `/api/v2`. This matters only if you set your own.

## 0.4.0

- One text to many numbers, with a result for each: `To(numbers...).SendEach` in Go, `to_many(numbers).send_each` in Rust, and `Payamak::to(...$numbers)->sendEach` in PHP. Kavenegar, sms.ir, Payam Resan, Magfa, Asanak, Amoot, and Najva get the numbers in one request.
- The credit of all your providers together: `Credits`, `credits`, `Payamak::credits`, and the command `payamak:credit`.
- An alert when the credit is low. Set `KAVENEGAR_LOW_CREDIT`, or the same for another provider, and the schedule checks it every hour. The alert goes to the log, to the numbers in `PAYAMAK_LOW_CREDIT_NUMBERS`, and to the listeners of the new event `CreditLow`.

To use the alerts in PHP with a `config/payamak.php` that you published, add the `low_credit` lines of the package's file to yours. In Rust, `Account` and `PayamakConfig` have new fields, so code that makes one with every field needs them.

## 0.3.0

- Delivery reports through 13 providers: `Status` in Go, `status` in Rust, and `Payamak::status` in PHP.
- The account's credit through 14 providers: `Credit`, `credit`, and `Payamak::credit`.
- Received messages through nine providers: `Received`, `received`, and `Payamak::received`.
- Sending a text later through seven providers: `At`, `at`, and `->at()`. The others are skipped, as for calls.
- The fake for tests answers these too.

In Rust, `Delivery` and `Sent` have a new `at` field, so code that makes one with every field needs it.

## 0.2.0

- Voice calls that read a login code or a text, through Kavenegar, Ghasedak, Melipayamak, FarazSMS, Payam Resan, IPPanel, Asanak, Mediana, and MsgWay: `Call` and `CallTemplate` in Go, `call` and `call_template` in Rust, and `call` and `callTemplate` in PHP.
- Templates from your own place, such as a table that an admin can change: `Config.FindTemplate` in Go, `with_templates` in Rust, and `Payamak::findTemplatesUsing` in PHP.
- The PHP package installs with Guzzle 8, which new Laravel applications have.
- The Rust package works with Laravel Rust 0.6 and 0.7. Version 0.1.0 said that it works with 0.5, but it needs 0.6.
- The guide has a table of what each provider can do.

To upgrade, run the application's migrations, which add a `voice` column to `payamak_messages`. In Rust, `Message` and `Delivery` have a new `voice` field, so code that makes one with every field needs it.

## 0.1.0

The first version, for Laravel Go, Laravel Rust, and Laravel for PHP.
