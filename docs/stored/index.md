# Store sent messages in the database

Keep a history of messages in a table, and read it as JSON or in a page.

The package can keep every message in a table, for reports or for a page that shows the messages during development. This is off by default, and you publish the files that you need.

## Publishing the files

| | PHP | Go and Rust |
| --- | --- | --- |
| **Migrations** | `php artisan vendor:publish --tag=payamak-migrations` | `laravel payamak:publish migrations` |
| **Page** | `php artisan vendor:publish --tag=payamak-views` | `laravel payamak:publish views` |
| **Settings** | `php artisan vendor:publish --tag=payamak-config` | In code |

These commands copy the files into your application, where you may change them. A file that already exists isn't changed.

## Storing messages

1. Publish the migrations and run `migrate`.
2. Set `PAYAMAK_STORE=true` in `.env`.

The table has these columns:

| Column | Content |
| --- | --- |
| `to` | The number |
| `text`, `template`, `vars` | What was sent |
| `voice` | Whether it was a voice call |
| `status` | `sent`, `failed`, or `unconfirmed`. `sent` means that the provider accepted the message |
| `provider`, `provider_id` | The provider that sent it, and its ID there |
| `error` | Why it failed |
| `created_at` | The time, in UTC |

> [!WARNING]
> The table has your users' numbers and login codes. Delete old rows on a schedule.

## Messages as JSON

The package has a handler that returns the newest 50 stored messages. It adds no route for the handler, so choose the address yourself:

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

The response looks like this:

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

> [!WARNING]
> The messages may have login codes. Add this route only in local development, as in the example, or behind a login that only your team has.

## The messages page

You may publish a page that shows these messages and updates by itself. Add its route beside the one above. The page reads the messages from `/payamak`, which is a constant in the published file:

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

