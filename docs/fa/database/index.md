# نگه داشتن پترن پیامک در پایگاه داده

پترن‌ها را از جدول خودتان بخوانید تا مدیر سایت بدون انتشار نسخه‌ی جدید آن‌ها را عوض کند.

اگر پترن‌ها در یک جدول باشند، مدیر سایت می‌تواند بدون انتشار نسخه‌ی جدید آن‌ها را عوض کند. پکیج برای هر پترن تابع شما را با همان اسمی که رویش گذاشته‌اید صدا می‌زند. اگر تابع چیزی پیدا نکند، پترن از تنظیمات خوانده می‌شود، پس می‌توانید هر دو را داشته باشید. جدولی اجباری نیست و پکیج هم آن را نمی‌سازد. شما تصمیم می‌گیرید پترن‌ها کجا بمانند.

## ساختن جدول

برای نمونه، یک migration برای جدولی به اسم `sms_templates` بسازید:

| ستون | نوع | مثال |
| --- | --- | --- |
| `name` | رشته | `order`، اسمی که در کد می‌نویسید |
| `provider` | رشته | `kavenegar` |
| `template_id` | رشته، پیش‌فرض خالی | `order-sent` |
| `params` | رشته، پیش‌فرض خالی | `token=number,token10=name` |
| `text` | رشته، پیش‌فرض خالی | `سفارش {number} ارسال شد.` برای سرویسی که پترن ندارد |

`name` و `provider` با هم باید یکتا (unique) باشند. هر ردیف نسخه‌ی یک سرویس از یک پترن است.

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


## کش

کش برای این است که تابع برای هر پیامِ پترن‌دار اجرا می‌شود. وقتی مدیر پترنی را ذخیره می‌کند، کلید آن را پاک کنید تا تغییر همان لحظه کار کند: در Go با `cache.Forget(ctx, "sms-template:"+name)`، در Rust با `cache::forget(&format!("sms-template:{name}")).await?` و در PHP با `Cache::forget("sms-template:$name")`.

## وقتی چیزی اشتباه است

- **اشتباه در یک ردیف**، مثلاً حروف به‌جای شماره‌ی پترن sms.ir، هنگام ارسال خطا می‌دهد، نه هنگام بالا آمدن برنامه. پس بگذارید مدیر بعد از هر تغییر یک پیام آزمایشی بفرستد.
- **اگر پایگاه داده قطع باشد** همان خطا را می‌گیرید و چیزی ارسال نمی‌شود. پکیج بی‌خبر سراغ تنظیمات نمی‌رود.
- با سرویس `fake` این تابع صدا زده نمی‌شود و صفحه‌ی پیام‌ها اسم پترن و متغیرهایش را نشان می‌دهد.
- در جدول فقط شماره‌ی پترن و مقدارهایش هست. خود متن را باز هم باید در پنل سرویس بسازید و تأیید بگیرید، به‌جز `text`.

