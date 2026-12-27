# Keep SMS templates in your database

Read templates from a table of your own, so that an admin changes them without a new release.

With templates in a table, an admin can change them without a new release. The package asks your function for each template, by the name that you gave it. When your function finds nothing, the template comes from the settings, so you can keep both. No table is required, and the package doesn't make one: how you store templates is up to you.

## Making the table

For example, make a migration for a table with the name `sms_templates`:

| Column | Type | Example |
| --- | --- | --- |
| `name` | String | `order`, the name that your code sends |
| `provider` | String | `kavenegar` |
| `template_id` | String, empty by default | `order-sent` |
| `params` | String, empty by default | `token=number,token10=name` |
| `text` | String, empty by default | `Order {number} was sent.` It is for a provider without templates |

Make `name` and `provider` unique together. Each row is one provider's version of a template.

## Reading the templates

Give the package a function that reads the rows:

```go
// models/sms_template.go
type SMSTemplate struct {
	Provider   string
	TemplateID string
	Params     string
	Text       string
}

func FindSMSTemplate(ctx context.Context, name string) (map[string]payamak.Template, error) {
	return cache.Remember(ctx, "sms-template:"+name, 10*time.Minute, func(ctx context.Context) (map[string]payamak.Template, error) {
		rows, err := db.Table("sms_templates").
			Select("provider", "template_id", "params", "text").
			Where("name", "=", name).
			Get[SMSTemplate](ctx)

		templates := map[string]payamak.Template{}
		for _, row := range rows {
			template := payamak.Template{ID: row.TemplateID, Text: row.Text}
			if row.Params != "" {
				template.Params = strings.Split(row.Params, ",")
			}
			templates[row.Provider] = template
		}

		return templates, err
	})
}
```

```go
// bootstrap/app.go
// In Options:
Packages: []laravel.Package{
	payamak.New(func(cfg *payamak.Config) {
		cfg.FindTemplate = models.FindSMSTemplate
	}),
},
```

```rust
// src/models/sms_template.rs
use std::collections::BTreeMap;

use laravel::db::{self, col};
use laravel::cache;
use laravel::prelude::*;
use laravel_payamak::{FindTemplate, Template};
use serde::{Deserialize, Serialize};

#[derive(db::FromRow, Serialize, Deserialize)]
struct SmsTemplate {
    provider: String,
    template_id: String,
    params: String,
    text: String,
}

pub struct SmsTemplates;

impl FindTemplate for SmsTemplates {
    async fn find(&self, name: &str) -> laravel::Result<BTreeMap<String, Template>> {
        let key = format!("sms-template:{name}");
        let rows: Vec<SmsTemplate> = cache::remember(&key, 10.minutes(), async || {
            db::table("sms_templates").filter(col("name").eq(name)).get().await
        })
        .await?;

        Ok(rows
            .into_iter()
            .map(|row| {
                let template = if row.text.is_empty() {
                    Template::id(row.template_id).params(row.params.split(',').filter(|param| !param.is_empty()))
                } else {
                    Template::text(row.text)
                };

                (row.provider, template)
            })
            .collect())
    }
}
```

```rust
// src/app.rs
// In with_providers:
providers.add(PayamakServiceProvider::new().with_templates(SmsTemplates));
```

```php
// app/Providers/AppServiceProvider.php
use Illuminate\Support\Facades\Cache;
use Illuminate\Support\Facades\DB;
use Negahi\Payamak\Facades\Payamak;

public function boot(): void
{
    Payamak::findTemplatesUsing(fn (string $name): array => Cache::remember(
        "sms-template:$name",
        now()->addMinutes(10),
        fn () => DB::table('sms_templates')->where('name', $name)->get()
            ->mapWithKeys(fn (object $row) => [$row->provider => [
                'id' => $row->template_id,
                'params' => $row->params === '' ? [] : explode(',', $row->params),
                'text' => $row->text,
            ]])
            ->all(),
    ));
}
```

## Caching

The cache is there because the function runs for every message with a template. When an admin saves a template, remove its key, and the change works at once: `cache.Forget(ctx, "sms-template:"+name)` in Go, `cache::forget(&format!("sms-template:{name}")).await?` in Rust, or `Cache::forget("sms-template:$name")` in PHP.

## When something is wrong

- **A mistake in a row**, such as letters in the number of an sms.ir template, is an error when you send, not when the application starts. So let the admin send a test message after a change.
- **When the database is down**, you get its error, and nothing is sent. The package doesn't use the settings in secret.
- With the `fake` provider, the function isn't asked, so the inbox shows the template's name and variables without it.
- The table has only the template's number and its values. The text itself must still be made and approved in the provider's panel, except for `text`.

