# Keep the sent messages in the database

Publish the table and the page of the messages, or read them in JSON.

The package can keep every message in a table, for a report or for a page that shows the messages during development. All of it is off, and none of it comes by itself: your application's database is made only by your application's own migrations.

## What you can publish

| | PHP | Go and Rust |
| --- | --- | --- |
| **Migrations** | `php artisan vendor:publish --tag=payamak-migrations` | `laravel payamak:publish migrations` |
| **Page** | `php artisan vendor:publish --tag=payamak-views` | `laravel payamak:publish views` |
| **Settings** | `php artisan vendor:publish --tag=payamak-config` | In code |

Publishing copies the files into your application, and from then on they are yours. A file that is already there stays as it is.

## Keeping the messages

1. Publish the migrations, and run `migrate`.
2. Set `PAYAMAK_STORE=true`.

| Column | |
| --- | --- |
| `to` | The number |
| `text`, `template`, `vars` | What was sent |
| `voice` | Whether it was a voice call |
| `status` | `sent`, `failed`, or `unconfirmed` |
| `provider`, `provider_id` | Who sent it, and its number there |
| `error` | Why it failed |
| `created_at` | When, in UTC |

The table then has your users' numbers and login codes, so delete old rows on a schedule. `sent` means that the provider accepted the message, not that the phone got it.

## The messages in JSON

The package has a handler that answers with the newest 50 stored messages. It adds no route for it, so choose the address yourself:

```go
// routes/web.go
if cfg.App.Env == config.Local {
	route.Get("/payamak", payamak.Inbox)
}
```

```rust
// src/app.rs
// In with_routing(|routing, config| ...):
if config.app.env.is_local() {
    routing.web(|route| {
        route.get("/payamak", laravel_payamak::inbox);
    });
}
```

```php
// routes/web.php
use Negahi\Payamak\Http\Inbox;

if (app()->isLocal()) {
    Route::get('/payamak', Inbox::class);
}
```

It answers like this:

```json
{
  "data": [
    {
      "id": 2,
      "to": "09121234567",
      "text": null,
      "template": "login",
      "vars": { "code": "4821" },
      "voice": false,
      "status": "sent",
      "provider": "fake",
      "provider_id": "7624965352755521",
      "error": null,
      "created_at": "2026-12-26T09:41:07Z"
    }
  ]
}
```

**The messages can have login codes**, so add this route only in local development, as above, or behind a login that only your team has.

## The page

If you don't want to make a page of your own, publish ours, and give it an address in the same place. It reads the messages from `/payamak`, which is a constant in the file, and updates by itself:

```go
// routes/web.go
route.View("/payamak/page", "payamak.inbox", nil)
```

```rust
// src/app.rs
route.view("/payamak/page", "payamak.inbox");
```

```php
// routes/web.php
Route::view('/payamak/page', 'vendor.payamak.inbox');
```

