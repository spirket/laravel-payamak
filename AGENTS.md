# laravel-payamak

Text messages and voice calls through Iranian providers for Laravel in Go, Rust, and PHP. One repository has three packages with the same features: a Go module at the root, a Rust crate in `rust/`, and a Composer package in `php/`.

To use the package in an application, read `resources/boost/skills/laravel-payamak/SKILL.md` instead. This file is for changing the package.

## Layout

The packages have a light CQRS. An action changes something and has the rules, a query only reads, and the facade, the notification channel, and the page only call them.

| Path | Has |
| --- | --- |
| `payamak.go`, `rust/src/payamak.rs`, `php/src/{PayamakManager,PendingMessage}.php` | What an application calls |
| `send_message.go`, `rust/src/actions/send_message.rs`, `php/src/Actions/SendMessage.php` | The action that sends: the order of the providers, templates, and failover |
| `send_each.go`, `rust/src/actions/send_each.rs`, `SendMessage::handleEach()`, `php/src/Actions/Streak.php` | The action that sends one text to many numbers. Only the numbers that weren't sent go on to the next provider. A provider gets no more requests after several failures in a row |
| `record_message.go`, `rust/src/actions/record_message.rs`, `php/src/Actions/RecordMessage.php` | The action that stores a message and dispatches its event |
| `ask_provider.go`, `rust/src/ask_provider.rs`, `php/src/Queries/AskProvider.php` | The queries that ask a provider for a delivery report, the credit, and received messages |
| `credits.go`, `rust/src/credits.rs`, `php/src/{Actions/AlertLowCredit,Console/CreditCommand}.php` | The credit of all the providers, the command, and the alerts |
| `latest_messages.go`, `rust/src/queries.rs`, `php/src/Queries/LatestMessages.php` | The query for the stored messages |
| `kavenegar.go` and the like, `rust/src/providers/`, `php/src/Providers/` | One provider's requests and answers each |
| `provider.go`, `rust/src/{api,provider}.rs`, `php/src/Providers/HttpProvider.php` | What a missing or unreadable answer means |
| `message.*`, `php/src/{Number,TemplateVersion}.php` | Numbers and templates |
| `inbox.*`, `rust/src/inbox.*`, `php/src/Http/`, `php/resources/views/` | The stored messages in JSON, and the page that reads them. The application adds the routes. The page is the same file in the three packages |
| `publish.go`, `internal/migrations/`, `rust/src/publish.rs`, `rust/database/migrations/`, `PayamakServiceProvider::boot()` | What the application can publish: the migrations and the page. Never change the name of a migration, because databases have already run it |
| `Config.FindAccounts`, `rust/src/accounts.rs`, `PayamakManager::accountsUsing()` | Accounts from the application. They are asked for in each operation and never kept |
| `Config.FindTemplate`, `rust/src/templates.rs`, `PayamakManager::findTemplatesUsing()` | Templates from the application, such as from its database. The package has no table for them |
| `payamaktest/`, `rust/src/fake.rs`, `php/src/Testing/` | The fake for tests |
| `tools/docs/` | `build.js`, which makes the site from `README.md` and `README.fa.md`: each `##` heading is a page |
| `docs/` | The site on GitHub Pages. Only `style.css`, `site.js`, `fonts/`, and `images/` are written by hand |
| `testdata/cases.json` | Requests, answers, and results that all three packages test. `rust/testdata/` has a copy, and a test compares them |

## Adding a provider

The core knows no provider by name, so a new one doesn't change it:

1. Write its module. `smsir.go`, `rust/src/providers/smsir.rs`, and `php/src/Providers/SmsIr.php` are good examples. It has the address, what it needs, its requests, and what each answer means. The shared HTTP, timeouts, and mapping of missing answers stay in the files above.
2. Add its line to the list in `provider.go`, `rust/src/providers.rs`, and `php/src/Settings.php`, its name to `config.go`, and its account to `php/config/payamak.php`.
3. Add its cases to `testdata/cases.json`: text, template, each kind of refusal, and a lost answer. Add its address to `URLS` in `rust/tests/cases.rs`, and its name to `has_password` there if it has a password in place of a key.
4. Give each refusal in its documentation its code from `Failure`: `no_credit`, `invalid_key`, `template_missing`, and the like. One that doesn't fit is `rejected`.
5. If its documentation has voice calls, add them: `call` in Go, `CALLS` and `voice()` in PHP, and `calls` in Rust, with what a call can read, and a case with `"voice": true`. Look at the provider's whole list of methods, because calls are often in another part of it.
6. If its documentation shows the answers, add its delivery reports, credit, received messages, and sending later: `status`, `credit`, `received`, and `schedules` in Go and Rust, and the methods of the same names and `SCHEDULES` in PHP, with cases that have `"ask"` or `"at"`. Leave out what the documentation doesn't explain, such as a time without its zone.
7. If one request can send a text to many numbers and gives an ID for each, add that: `many` and `atOnce` in Go, `many` and `at_once` in Rust, and `texts()` and `AT_ONCE` in PHP, with a case that has `"each"`. Match each ID by the number or by our own ID when the answer has one. By order only, a list of another length can't be read.
8. Add it to the tables in both READMEs. The table of what each provider can do says only what its documentation says.

## Checks

```shell
gofmt -l . && go vet ./... && go test -race ./...
cd rust && cargo fmt --check && cargo clippy --all-targets -- -D warnings && cargo test
composer install && composer test && composer analyse && composer format -- --test
cd tools/docs && npm install && npm run build
```

## Rules

- Keep it light: no command bus, no handler classes, and no layer that has only one caller and adds nothing.
- Change Go, Rust, and PHP together. Add a case to `testdata/cases.json` for each change in a provider, and copy the file to `rust/testdata/`.
- Every answer is one of four: sent, rejected, refused, or unknown. Only rejected goes on to the next provider. When it isn't certain that a message wasn't sent, the answer is unknown, because a person could get it twice.
- A provider's documentation decides what a code means, not another package. An unknown code is unknown.
- Keys, passwords, and Kavenegar's address never go into an error or the log. Neither does the number, except from the fake provider.
- Nothing that happens after a message is sent can fail it: storing and events only report their mistakes.
- The package adds no table, route, or page to an application by itself. All of them come by publishing or from the application's own code.
- An amount is a whole number, and money is in rials.
- Tests never use a real account.
- Write each change of the guide in `README.md` and `README.fa.md`, then build the site. Never edit a page in `docs/`. A new `##` heading needs its name in `order` in `build.js`, with a title and a summary in both languages.
- `docs/` and `tools/` have a `go.mod` only to keep them out of the module that Go downloads.
- Don't publish, tag, or change a version. The maintainer does that.
