# Laravel Payamak — Iranian SMS providers and failover

Send SMS and voice messages through 16 Iranian providers in Laravel. Configure templates, fallback providers and delivery reports in PHP, Go or Rust.

One way to send through 16 providers, with failover that stops when a message may have been sent already.

- [Install Laravel Payamak in PHP, Go, or Rust](https://spirket.github.io/laravel-payamak/install/index.md): Add the package to an application in Laravel for PHP, Laravel Go, or Laravel Rust, and choose a provider.
- [Send an SMS from Laravel](https://spirket.github.io/laravel-payamak/send/index.md): Send a text message to one Iranian mobile number, or the same text to many numbers.
- [Iranian SMS providers for Laravel: Kavenegar, sms.ir, Melipayamak, and 13 more](https://spirket.github.io/laravel-payamak/providers/index.md): The 16 supported providers, the variables that each one needs, and how to use a sandbox.
- [Features of each Iranian SMS provider](https://spirket.github.io/laravel-payamak/features/index.md): Text, templates, voice calls, delivery reports, and more: what the package supports with each of the 16 providers.
- [SMS templates and login codes in Laravel](https://spirket.github.io/laravel-payamak/templates/index.md): Define a template once under your own name, and send it through any provider.
- [Keep SMS templates in your database](https://spirket.github.io/laravel-payamak/database/index.md): Read templates from a table of your own, so that an admin can change them without a new release.
- [Keep the SMS providers' accounts in your database](https://spirket.github.io/laravel-payamak/accounts/index.md): Read the providers and their keys from a table of your own, so that a change applies to the next message.
- [Voice calls with a login code](https://spirket.github.io/laravel-payamak/calls/index.md): Read a text or a login code to a person in a phone call, through nine providers.
- [SMS delivery reports, credit, and scheduling](https://spirket.github.io/laravel-payamak/reports/index.md): Check whether a message arrived, watch your credit, read received messages, and schedule a text.
- [SMS failover between providers](https://spirket.github.io/laravel-payamak/failover/index.md): Let the next provider send a message when the first one can't, without sending it twice.
- [Handle SMS errors in Laravel](https://spirket.github.io/laravel-payamak/errors/index.md): The three ways in which a message can fail, when it is safe to try again, and the code of each error.
- [SMS notifications and queues in Laravel](https://spirket.github.io/laravel-payamak/notifications/index.md): Send text messages through Laravel's notifications, now or from a queue.
- [A fake SMS provider for development](https://spirket.github.io/laravel-payamak/fake/index.md): Send nothing during development, and read every message in the log.
- [Test text messages in Laravel](https://spirket.github.io/laravel-payamak/tests/index.md): Check what your application sent, and make a provider fail in a test.
- [Add a custom SMS provider](https://spirket.github.io/laravel-payamak/custom/index.md): Add a provider that the package doesn't have, and use it with failover, templates, and tests.
- [Events for sent and failed messages](https://spirket.github.io/laravel-payamak/events/index.md): Listen for messages that were sent, messages that failed, and accounts that run low on credit.
- [Store sent messages in the database](https://spirket.github.io/laravel-payamak/stored/index.md): Keep a history of messages in a table, and read it as JSON or in a page.
- [Configure Laravel Payamak](https://spirket.github.io/laravel-payamak/settings/index.md): Find Laravel Payamak environment variables and defaults for SMS providers, templates and delivery settings.
- [Prepare Laravel Payamak for production](https://spirket.github.io/laravel-payamak/live/index.md): What to check before you send messages to real users, and how to limit login codes.
- [Migrate from kavenegar/laravel to Laravel Payamak](https://spirket.github.io/laravel-payamak/migrate/index.md): Move a Laravel application from the kavenegar/laravel package: the API key, messages, verify lookup templates, and notifications.
- [Upgrade Laravel Payamak](https://spirket.github.io/laravel-payamak/upgrade/index.md): Review Laravel Payamak migrations, inbox settings and provider credit units before updating SMS delivery.
- [Security notes for Laravel Payamak](https://spirket.github.io/laravel-payamak/notes/index.md): What the package keeps out of its logs, how each provider receives your key, and how to report a vulnerability.
