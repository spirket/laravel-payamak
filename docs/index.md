# Laravel Payamak: Iranian SMS for PHP, Golang, and Rust

Text messages (SMS) through Kavenegar, sms.ir, Melipayamak, and 13 more Iranian providers for Laravel PHP, Laravel Go (Golang), and Laravel Rust, with failover, templates, and a fake provider.

One way to send through 16 providers, with failover that stops when a message may have been sent already.

- [Install Laravel Payamak in PHP, Go, or Rust](https://spirket.github.io/laravel-payamak/install/index.md): Add the package to an application in Laravel Go, Laravel Rust, or Laravel for PHP, and choose a provider.
- [Send an SMS from Laravel](https://spirket.github.io/laravel-payamak/send/index.md): One line sends a text message to an Iranian mobile number, or one text to many numbers.
- [Iranian SMS providers for Laravel: Kavenegar, sms.ir, Melipayamak, and 13 more](https://spirket.github.io/laravel-payamak/providers/index.md): The 16 providers, the variables that each one needs, and how each one takes templates.
- [What each Iranian SMS provider can do](https://spirket.github.io/laravel-payamak/features/index.md): Text, templates, voice calls, and more: what the package does with each of the 16 providers, and what only the provider offers.
- [SMS templates and login codes in Laravel](https://spirket.github.io/laravel-payamak/templates/index.md): One name of your own for a template at every provider, for login codes and orders.
- [Keep SMS templates in your database](https://spirket.github.io/laravel-payamak/database/index.md): Read templates from a table of your own, so that an admin changes them without a new release.
- [Keep the SMS providers' accounts in your database](https://spirket.github.io/laravel-payamak/accounts/index.md): Read the providers and their keys from a table of your own, so that a change works at once.
- [Voice calls with a login code](https://spirket.github.io/laravel-payamak/calls/index.md): A call reads a text or a login code to the person, through the nine providers that have it.
- [SMS delivery reports, credit, and sending later](https://spirket.github.io/laravel-payamak/reports/index.md): Ask whether a message arrived, get an alert when the credit runs low, read the messages that people sent you, and send a text later.
- [SMS failover between providers](https://spirket.github.io/laravel-payamak/failover/index.md): When a provider refuses a message or is down, the next one sends it. A message that may have been sent already isn't sent again.
- [Errors when a text message isn't sent](https://spirket.github.io/laravel-payamak/errors/index.md): The three kinds of failure, which of them are safe to try again, and the code of each.
- [SMS notifications and queues in Laravel](https://spirket.github.io/laravel-payamak/notifications/index.md): Send a text message as a notification, now or from the queue.
- [A fake SMS provider for development](https://spirket.github.io/laravel-payamak/fake/index.md): Nothing is sent during development, and every message goes to the log.
- [Test text messages in Laravel](https://spirket.github.io/laravel-payamak/tests/index.md): Assert what was sent, and turn failures on, one provider at a time.
- [Add your own SMS provider](https://spirket.github.io/laravel-payamak/custom/index.md): A provider of your own works with failover, templates, and tests.
- [Events for sent and failed messages](https://spirket.github.io/laravel-payamak/events/index.md): Listen for each message that was sent or that failed.
- [Keep the sent messages in the database](https://spirket.github.io/laravel-payamak/stored/index.md): Publish the table and the page of the messages, or read them in JSON.
- [Settings of Laravel Payamak](https://spirket.github.io/laravel-payamak/settings/index.md): Every variable of the package and what it is unless you set it.
- [Before you go live with a provider](https://spirket.github.io/laravel-payamak/live/index.md): What to check with your own account, line, and templates, and a limit for login codes.
- [Good to know about Laravel Payamak](https://spirket.github.io/laravel-payamak/notes/index.md): How each provider gets its key, and what stays out of the log.
