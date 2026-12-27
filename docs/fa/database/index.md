# نگه داشتن پترن پیامک در دیتابیس

پترن‌ها را از جدول خودتان بخوانید تا مدیر سایت بدون انتشار نسخه‌ی جدید آن‌ها را تغییر دهد.

می‌توانید پترن‌ها را در جدولی از دیتابیس خودتان نگه دارید تا مدیر سایت بدون انتشار نسخه‌ی جدید آن‌ها را تغییر دهد. پکیج تابع شما را با نام پترن صدا می‌زند. اگر تابع چیزی برنگرداند، پترن از تنظیمات خوانده می‌شود، پس می‌توانید از هر دو روش با هم استفاده کنید.

## ساخت جدول

پکیج این جدول را نمی‌سازد. برای نمونه، می‌توانید یک مایگریشن برای جدولی با نام `sms_templates` بنویسید که هر ردیف آن، نسخه‌ی یک سرویس از یک پترن باشد:

| ستون | نوع | مثال |
| --- | --- | --- |
| `name` | رشته | `order`، نامی که در کد می‌نویسید |
| `provider` | رشته | `kavenegar` |
| `template_id` | رشته، پیش‌فرض خالی | `order-sent` |
| `params` | رشته، پیش‌فرض خالی | `token=number,token10=name` |
| `text` | رشته، پیش‌فرض خالی | `سفارش {number} ارسال شد.` برای سرویسی که پترن ندارد |

روی `name` و `provider` با هم یک ایندکس یکتا (unique) بگذارید.

## خواندن پترن‌ها

تابعی به پکیج بدهید که ردیف‌ها را بخواند:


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
// داخل Options:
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
// داخل with_providers:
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


## کش

این تابع برای هر پیامی که پترن دارد اجرا می‌شود، بنابراین نمونه‌ی بالا نتیجه را ۱۰ دقیقه در کش نگه می‌دارد. وقتی مدیر سایت پترنی را ذخیره می‌کند، کلید آن را از کش پاک کنید تا تغییر بلافاصله اعمال شود:


```go
cache.Forget(ctx, "sms-template:"+name)
```

```rust
cache::forget(&format!("sms-template:{name}")).await?;
```

```php
Cache::forget("sms-template:$name");
```


## خطا در پترن‌های ذخیره‌شده

- اشتباه در یک ردیف، مانند نوشتن حروف به‌جای شماره‌ی پترن sms.ir، هنگام ارسال خطا می‌دهد و نه هنگام اجرای برنامه. امکانی فراهم کنید که مدیر بعد از هر تغییر یک پیام آزمایشی ارسال کند.
- اگر دیتابیس در دسترس نباشد، خطای آن را می‌گیرید و چیزی ارسال نمی‌شود. پکیج در این حالت از تنظیمات استفاده نمی‌کند.
- سرویس `fake` تابع شما را صدا نمی‌زند. نام پترن و متغیرهای آن در لاگ نوشته می‌شود.
- جدول فقط شناسه‌ی پترن و مقدارهای آن را دارد. متن پترن را باید در پنل سرویس بسازید و تایید بگیرید، مگر اینکه از `text` استفاده کنید.

