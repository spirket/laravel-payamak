# Upgrade Laravel Payamak

Review Laravel Payamak migrations, inbox settings and provider credit units before updating SMS delivery.

The [changelog](https://github.com/spirket/laravel-payamak/blob/main/CHANGELOG.md) has every change. These versions need a change in your application:

## Upgrading to 0.5

- **Stored messages:** publish the migrations and set `PAYAMAK_STORE=true`, because the package no longer creates the table. Keep the names of the files, so that a database that has already run them doesn't run them again.
- **The messages page:** publish the page and add [its two routes](../stored/#json). The `PAYAMAK_INBOX` variable no longer exists.
- **Credit in rials:** the credit of FarazSMS is now in rials, so multiply `FARAZSMS_LOW_CREDIT` by ten. The amount of a balance is an `int64` in Go, an `i64` in Rust, and an `int` in PHP.
- **Rust:** `ProviderError::Rejected` has a `Failure` before its text, `credits()` returns a `Result`, and `PayamakConfig::store` is a `bool`. `Account`, `Attempt`, `Error::Request`, and `MessageSent` have new fields.

## Upgrading to 0.4

- **PHP:** if you published `config/payamak.php`, copy the `low_credit` lines of the package's file into your accounts.
- **NikSMS:** if you set your own `URL`, remove `/api/v2` from it.
- **Rust:** `Account` and `PayamakConfig` have new fields.

