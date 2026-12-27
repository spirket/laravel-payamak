# Keep SMS templates in your database

Read templates from a table of your own, so that an admin can change them without a new release.

You may keep the templates in a table of your own, so that an admin can change them without a new release. The package calls your function with the name of the template. If the function returns nothing, the package uses the template from the settings, so you can use both.

## Creating the table

The package doesn't create this table. For example, you may create a migration for a table named `sms_templates`, where each row is one provider's version of a template:

| Column | Type | Example |
| --- | --- | --- |
| `name` | String | `order`, the name that your code sends |
| `provider` | String | `kavenegar` |
| `template_id` | String, empty by default | `order-sent` |
| `params` | String, empty by default | `token=number,token10=name` |
| `text` | String, empty by default | `Order {number} was sent.` It is for a provider without templates |

Add a unique index on `name` and `provider` together.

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

The function runs for every message that has a template, so the example caches its result for 10 minutes. When an admin saves a template, remove its key from the cache, and the change applies at once:

```go
cache.Forget(ctx, "sms-template:"+name)
```

```rust
cache::forget(&format!("sms-template:{name}")).await?;
```

```php
Cache::forget("sms-template:$name");
```

## Errors in stored templates

- A mistake in a row, such as letters in the number of an sms.ir template, gives an error when you send and not when the application starts. Let the admin send a test message after each change.
- If the database is down, you get its error and nothing is sent. The package doesn't fall back to the settings.
- The `fake` provider doesn't call your function. The log has the name of the template and its variables.
- The table has only the ID of the template and its values. You must still create the text in the provider's panel and have it approved, except when you use `text`.

