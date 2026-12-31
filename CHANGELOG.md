# Changelog

## 1.0.0

The first stable version. From now on, only a new major version can break your code. Your code needs no change.

- **IPPanel:** an answer without a readable status counted as not sent, so the text could go again through the next provider. Now the message is unconfirmed.
- **Go:** the same was true for Kavenegar and Najva. And an answer with something that isn't an ID in the place of the message's ID, such as `true` or an empty list, counted as sent.
- **PHP:** an answer of SMS.ir or IPPanel whose IDs aren't a list is unconfirmed now. Its first character was taken as the ID.

## 0.5.2

A text to many numbers, with `SendEach`, `send_each`, or `sendEach`, is safer for long lists:

- **One failure no longer ends the list.** When a provider rejected one request, such as with "too many requests", the rest of the numbers failed without a try. Now they still get the text. The package gives up on a provider only when the account has no credit or a wrong key, or after several failures in a row.
- **A provider that stops answering no longer holds the job for hours.** After three requests in a row without an answer, the rest of the numbers go to the next provider, or fail as not sent. Their reason starts with `not tried`.
- **Messages are stored while the text goes out,** and their events come then too, after each hundred numbers or each second. Before, a job that was killed in the middle left no trace of who had the text. With failover, the rows are now in the order in which the numbers were done.
- **PHP needs less memory** for a long list: 100,000 numbers now fit in the usual 128 MB.

Also:

- When the table is missing or the database is down, a long list makes at most two error reports, and not one for each number.
- When the text of a low-credit alert reaches none of your numbers, the next check sends it again. The log and the `CreditLow` event still come once.
- The guide shows how to delete old rows of `payamak_messages`.

Your code needs no change. If a test of yours makes every provider lose its answer for more than three numbers, the numbers after the third now fail in place of being unconfirmed.

## 0.5.1

- **A text to many numbers is stored faster:** the rows of `SendEach`, `send_each`, and `sendEach` go into `payamak_messages` a hundred at a time, and not one by one. When the database refuses a row, only that one isn't stored. The events of the numbers come after the rows, and there is still one for each.

## 0.5.0

- Accounts from your own place, such as a table that an admin can change: `Config.FindAccounts` in Go, `with_accounts` in Rust, and `Payamak::accountsUsing` in PHP. They are read for each message and never kept, so a change works without a restart, also under Octane and in queue workers.
- A code for each failed attempt, such as `no_credit` or `invalid_key`: `Attempt.Failure` in Go, and `attempt.failure` in Rust and PHP. The log and the fake for tests have it too.
- `MessageSent` has the attempts that failed before the message was sent.
- The package makes no table, route, or page by itself. You publish them.
- Credit is a whole number, and money is always in rials.

To upgrade:

- **If you use the table `payamak_messages`,** publish its migrations with `laravel payamak:publish migrations` in Go and Rust, or `php artisan vendor:publish --tag=payamak-migrations` in PHP. Keep the names of the files, so that a database that has run them doesn't run them again. Then set `PAYAMAK_STORE=true`, which is now off for the fake provider too.
- **If you use the page,** publish it with `laravel payamak:publish views` or `--tag=payamak-views`, and add two routes: one for the messages in JSON, and one for the page. The guide shows both. `PAYAMAK_INBOX` is gone.
- **FarazSMS's credit is in rials,** so make `FARAZSMS_LOW_CREDIT` ten times what it was.
- The amount of a balance is `int64` in Go, `i64` in Rust, and `int` in PHP.
- In Rust, `ProviderError::Rejected` has a `Failure` before its text, `credits()` returns a `Result`, `PayamakConfig::store` is a `bool`, and `Account`, `Attempt`, `Error::Request`, and `MessageSent` have new fields.

## 0.4.1

- Credit and delivery reports through NikSMS and Amoot, and received messages through Amoot. Every provider now tells its credit.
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
