# ارسال پیامک و کد تأیید در لاراول | Laravel Payamak

برای ارسال پیامک در لاراول از بین ۱۶ سرویس ایرانی انتخاب کنید. تنظیم الگو، سرویس جایگزین و گزارش تحویل را با مثال‌های PHP، Go و Rust ببینید.

یک روش ارسال برای ۱۶ سرویس ایرانی، با جایگزین خودکاری که اگر پیام شاید ارسال شده باشد، متوقف می‌شود.

- [نصب Laravel Payamak در PHP، Go یا Rust](https://spirket.github.io/laravel-payamak/fa/install/index.md): پکیج را به برنامه‌ای در Laravel برای PHP، Laravel Go یا Laravel Rust اضافه و یک سرویس انتخاب کنید.
- [ارسال پیامک در لاراول](https://spirket.github.io/laravel-payamak/fa/send/index.md): به یک شماره‌ی موبایل ایران پیامک ارسال کنید، یا یک متن را به چند شماره بفرستید.
- [سرویس‌های پیامک ایرانی برای لاراول: کاوه‌نگار، sms.ir، ملی‌پیامک و ۱۳ سرویس دیگر](https://spirket.github.io/laravel-payamak/fa/providers/index.md): ۱۶ سرویس پشتیبانی‌شده، متغیرهای مورد نیاز هر کدام و روش استفاده از محیط آزمایشی.
- [امکانات هر سرویس پیامک ایرانی](https://spirket.github.io/laravel-payamak/fa/features/index.md): متن، پترن، تماس صوتی، گزارش تحویل و امکانات دیگر: پکیج با هر یک از ۱۶ سرویس از چه چیزی پشتیبانی می‌کند.
- [پترن پیامک و کد ورود در لاراول](https://spirket.github.io/laravel-payamak/fa/templates/index.md): پترن را یک بار با نام دلخواه خود تعریف و از طریق هر سرویسی ارسال کنید.
- [نگه داشتن پترن پیامک در دیتابیس](https://spirket.github.io/laravel-payamak/fa/database/index.md): پترن‌ها را از جدول خودتان بخوانید تا مدیر سایت بدون انتشار نسخه‌ی جدید آن‌ها را تغییر دهد.
- [نگه داشتن حساب سرویس‌های پیامک در دیتابیس](https://spirket.github.io/laravel-payamak/fa/accounts/index.md): سرویس‌ها و کلیدهایشان را از جدول خودتان بخوانید تا هر تغییر از پیام بعدی اعمال شود.
- [تماس صوتی برای کد ورود](https://spirket.github.io/laravel-payamak/fa/calls/index.md): یک متن یا کد ورود را با تماس تلفنی برای مخاطب بخوانید، از طریق نُه سرویس.
- [گزارش تحویل پیامک، اعتبار و زمان‌بندی](https://spirket.github.io/laravel-payamak/fa/reports/index.md): رسیدن پیام را بررسی کنید، اعتبار را زیر نظر بگیرید، پیامک‌های دریافتی را بخوانید و متن را زمان‌بندی کنید.
- [جایگزین خودکار بین سرویس‌های پیامک](https://spirket.github.io/laravel-payamak/fa/failover/index.md): اگر سرویس اول نتواند پیام را ارسال کند، سرویس بعدی آن را ارسال می‌کند، بدون ارسال تکراری.
- [مدیریت خطاهای ارسال پیامک](https://spirket.github.io/laravel-payamak/fa/errors/index.md): سه نوع خطای ارسال پیام، زمان بی‌خطر بودن تلاش دوباره و کد هر خطا.
- [نوتیفیکیشن پیامکی و صف در لاراول](https://spirket.github.io/laravel-payamak/fa/notifications/index.md): پیامک را با نوتیفیکیشن‌های لاراول ارسال کنید، همان لحظه یا از صف.
- [سرویس fake پیامک برای زمان توسعه](https://spirket.github.io/laravel-payamak/fa/fake/index.md): هنگام توسعه چیزی ارسال نکنید و همه‌ی پیام‌ها را در لاگ بخوانید.
- [تست پیامک در لاراول](https://spirket.github.io/laravel-payamak/fa/tests/index.md): پیام‌های ارسال‌شده‌ی برنامه را بررسی کنید و در تست، یک سرویس را وادار به خطا کنید.
- [افزودن سرویس پیامک دلخواه](https://spirket.github.io/laravel-payamak/fa/custom/index.md): سرویسی را که در پکیج نیست اضافه کنید و از آن با جایگزین خودکار، پترن و تست استفاده کنید.
- [ایونت‌های ارسال و خطای پیامک](https://spirket.github.io/laravel-payamak/fa/events/index.md): به پیام‌های ارسال‌شده، پیام‌های ناموفق و کمبود اعتبار حساب‌ها گوش دهید.
- [ذخیره‌ی پیامک‌های ارسالی در دیتابیس](https://spirket.github.io/laravel-payamak/fa/stored/index.md): سابقه‌ی پیام‌ها را در یک جدول نگه دارید و آن را به صورت JSON یا در یک صفحه بخوانید.
- [تنظیمات Laravel Payamak](https://spirket.github.io/laravel-payamak/fa/settings/index.md): متغیرهای محیطی و مقادیر پیش‌فرض Laravel Payamak برای تنظیم سرویس پیامک، الگوها و ارسال را ببینید.
- [آماده‌سازی Laravel Payamak برای محیط واقعی](https://spirket.github.io/laravel-payamak/fa/live/index.md): مواردی که پیش از ارسال پیام به کاربران واقعی بررسی می‌کنید، و محدود کردن کد ورود.
- [مهاجرت از kavenegar/laravel به Laravel Payamak](https://spirket.github.io/laravel-payamak/fa/migrate/index.md): کد لاراول خود را از پکیج kavenegar/laravel منتقل کنید: کلید API، ارسال پیامک، پترن‌های VerifyLookup و نوتیفیکیشن‌ها.
- [به‌روزرسانی Laravel Payamak](https://spirket.github.io/laravel-payamak/fa/upgrade/index.md): برای ارتقای Laravel Payamak تغییرات ذخیرهٔ پیامک، تنظیمات صندوق ورودی و واحد اعتبار سرویس‌دهنده را مرور کنید.
- [نکته‌های امنیتی Laravel Payamak](https://spirket.github.io/laravel-payamak/fa/notes/index.md): چه اطلاعاتی در لاگ نمی‌آید، هر سرویس کلید را چگونه دریافت می‌کند و گزارش آسیب‌پذیری.
