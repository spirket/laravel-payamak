// Writes the pages of docs/ from README.md and README.fa.md, so the guide is written once. Each "##" heading is a page.
// Code blocks for Go, Rust, and PHP that follow each other become one block, and the reader chooses the language.
const fs = require("fs");
const path = require("path");
const hljs = require("highlight.js");
const { marked } = require("marked");

const docs = path.join(__dirname, "../../docs");
const name = "laravel-payamak";
const repo = path.join(__dirname, "../..");
const site = `https://spirket.github.io/${name}/`;
const person = "https://github.com/m-negahi";
const repository = `https://github.com/spirket/${name}`;

// A browser keeps style.css and site.js for a while. Their address changes with them, so a new page never gets an old one.
const version = require("crypto")
  .createHash("sha1")
  .update(["style.css", "site.js"].map((file) => fs.readFileSync(path.join(docs, file))).join(""))
  .digest("hex")
  .slice(0, 8);

// The pages, in the order of the "##" headings of both guides, without "Contents" and "License".
const order = ["install", "send", "providers", "features", "templates", "database", "accounts", "calls", "reports", "failover", "errors", "notifications", "fake", "tests", "custom", "events", "stored", "settings", "live", "migrate", "upgrade", "notes"];
// The parts of a page that "On this page" lists, in the order of its "###" headings.
const parts = {
  send: ["many"],
  providers: ["variables", "sender", "sandbox"],
  features: ["package", "table", "more", "provider"],
  templates: ["name", "send", "fields", "values", "spaces"],
  database: ["table", "read", "cache", "problems"],
  accounts: ["table", "read", "rules"],
  calls: ["call", "reads", "code", "rules"],
  reports: ["later", "status", "credit", "alert", "received", "problems", "fake"],
  errors: ["codes"],
  notifications: ["number", "write", "send", "rules"],
  tests: ["sent", "failover", "messages"],
  custom: ["write", "use", "calls"],
  stored: ["publish", "table", "json", "page"],
  live: ["limit"],
  migrate: ["key", "send", "templates", "notifications", "after"],
  upgrade: ["to-five", "to-four"],
};
const guides = { en: "README.md", fa: "README.fa.md" };
// The providers of the first page: the name in .env, in English, and in Persian.
const providers = [["kavenegar", "Kavenegar", "کاوه‌نگار"], ["smsir", "sms.ir", "sms.ir"], ["melipayamak", "Melipayamak", "ملی‌پیامک"], ["farapayamak", "Farapayamak", "فراپیامک"], ["farazsms", "FarazSMS", "فراز اس‌ام‌اس"], ["payamresan", "Payam Resan", "پیام‌رسان"], ["niksms", "NikSMS", "نیک اس‌ام‌اس"], ["ghasedak", "Ghasedak", "قاصدک"], ["magfa", "Magfa", "مگفا"], ["ippanel", "IPPanel", "آی‌پی‌پنل"], ["asanak", "Asanak", "آسانک"], ["amoot", "Amoot", "آموت"], ["msgway", "MsgWay", "راه پیام"], ["najva", "Najva", "نجوا"], ["mediana", "Mediana", "مدیانا"], ["raygansms", "Raygan SMS", "رایگان اس‌ام‌اس"]];
const commands = { go: "go get github.com/spirket/laravel-payamak", rust: "cargo add laravel-payamak", php: "composer require spirket/laravel-payamak" };

const languages = {
  en: {
    dir: "ltr",
    url: site,
    other: { lang: "fa", label: "فارسی" },
    title: "Laravel Payamak — Iranian SMS providers and failover",
    description:
      "Send SMS and voice messages through 16 Iranian providers in Laravel. Configure templates, fallback providers and delivery reports in PHP, Go or Rust.",
    titles: {
      install: "Install Laravel Payamak in PHP, Go, or Rust",
      send: "Send an SMS from Laravel",
      providers: "Iranian SMS providers for Laravel: Kavenegar, sms.ir, Melipayamak, and 13 more",
      features: "Features of each Iranian SMS provider",
      templates: "SMS templates and login codes in Laravel",
      database: "Keep SMS templates in your database",
      accounts: "Keep the SMS providers' accounts in your database",
      calls: "Voice calls with a login code",
      reports: "SMS delivery reports, credit, and scheduling",
      failover: "SMS failover between providers",
      errors: "Handle SMS errors in Laravel",
      notifications: "SMS notifications and queues in Laravel",
      fake: "A fake SMS provider for development",
      tests: "Test text messages in Laravel",
      custom: "Add a custom SMS provider",
      events: "Events for sent and failed messages",
      stored: "Store sent messages in the database",
      settings: "Configure Laravel Payamak",
      live: "Prepare Laravel Payamak for production",
      migrate: "Migrate from kavenegar/laravel to Laravel Payamak",
      upgrade: "Upgrade Laravel Payamak",
      notes: "Security notes for Laravel Payamak",
    },
    summaries: {
      install: "Add the package to an application in Laravel for PHP, Laravel Go, or Laravel Rust, and choose a provider.",
      send: "Send a text message to one Iranian mobile number, or the same text to many numbers.",
      providers: "The 16 supported providers, the variables that each one needs, and how to use a sandbox.",
      features: "Text, templates, voice calls, delivery reports, and more: what the package supports with each of the 16 providers.",
      templates: "Define a template once under your own name, and send it through any provider.",
      database: "Read templates from a table of your own, so that an admin can change them without a new release.",
      accounts: "Read the providers and their keys from a table of your own, so that a change applies to the next message.",
      calls: "Read a text or a login code to a person in a phone call, through nine providers.",
      reports: "Check whether a message arrived, watch your credit, read received messages, and schedule a text.",
      failover: "Let the next provider send a message when the first one can't, without sending it twice.",
      errors: "The three ways in which a message can fail, when it is safe to try again, and the code of each error.",
      notifications: "Send text messages through Laravel's notifications, now or from a queue.",
      fake: "Send nothing during development, and read every message in the log.",
      tests: "Check what your application sent, and make a provider fail in a test.",
      custom: "Add a provider that the package doesn't have, and use it with failover, templates, and tests.",
      events: "Listen for messages that were sent, messages that failed, and accounts that run low on credit.",
      stored: "Keep a history of messages in a table, and read it as JSON or in a page.",
      settings: "Find Laravel Payamak environment variables and defaults for SMS providers, templates and delivery settings.",
      live: "What to check before you send messages to real users, and how to limit login codes.",
      migrate: "Move a Laravel application from the kavenegar/laravel package: the API key, messages, verify lookup templates, and notifications.",
      upgrade: "Review Laravel Payamak migrations, inbox settings and provider credit units before updating SMS delivery.",
      notes: "What the package keeps out of its logs, how each provider receives your key, and how to report a vulnerability.",
    },
    groups: {
      "Get started": ["install", "send", "providers", "features"],
      Messages: ["templates", "database", "accounts", "calls", "reports", "failover", "errors", "notifications"],
      "Develop and test": ["fake", "tests", "custom"],
      Reference: ["events", "stored", "settings", "live", "migrate", "upgrade", "notes"],
    },
    headline: "Iranian SMS providers for Laravel in PHP, Go, and Rust",
    lead: "One way to send through 16 providers, with failover that stops when a message may have been sent already.",
    yes: "Yes",
    no: "No",
    only: "Show only providers with",
    shown: "{n} of {all} providers",
    start: "Start with the install",
    choose: "Choose your language. Every example follows it.",
    sim: {
      title: "See what failover does",
      message: "A login code goes to Kavenegar first, then to sms.ir.",
      ask: "What does Kavenegar answer?",
      answers: { sent: "It works", rejected: "No credit", down: "It is down", refused: "Wrong number", lost: "No answer" },
      again: "Allow duplicates for this message",
      first: {
        sent: "Sent.",
        rejected: "Refused the message. The next provider gets it.",
        down: "Couldn't be reached. The next provider gets it.",
        refused: "The number is the problem, so no provider should send it.",
        lost: "The answer never came. It may have been sent, so nothing more is tried.",
        again: "The answer never came. Duplicates are allowed, so the next provider gets it.",
      },
      second: { sent: "Sent.", idle: "Not asked." },
      result: { first: "Sent by kavenegar", second: "Sent by smsir", refused: "Failed: check the number", lost: "Unconfirmed: trying again could send it twice" },
      note: "This box shows the rules. It sends nothing.",
      more: "All the rules of failover",
    },
    add: "Add it to your app",
    addLead: "One command and three lines in .env. Until then the provider is fake, and nothing is really sent.",
    second: "Send a message",
    inbox: {
      title: "Read the login code without a phone",
      lead: "With the fake provider, nothing is sent. Publish the table and the page, and every message is there to read during development.",
      more: "Publish the page",
      caption: "A picture of the page that you can publish",
    },
    with: { title: "Works with 16 providers", lead: "Write a provider's name in .env. The code stays the same.", more: "What each provider needs", note: "The names and logos belong to their owners. The package works with their public APIs and isn't made with them." },
    does: "What it does",
    features: [
      ["providers", "16 providers, one way to send", "Change the provider in .env, not in the code."],
      ["failover", "Failover that you turn on", "A message that may have been sent already isn't sent again."],
      ["templates", "Templates with one name", "One name of your own for every provider, for login codes and orders."],
      ["calls", "Voice calls", "A call reads a login code when a text message doesn't arrive, through nine of the providers."],
      ["reports", "Reports, credit, and sending later", "Ask whether a message arrived, and get an alert before the credit runs out."],
      ["database", "Templates from your database", "An admin changes a template without a new release."],
      ["accounts", "Accounts from your database", "An admin changes a provider or a key, and it works at once."],
      ["errors", "A code for every failure", "Write your own text and alerts for no credit, a wrong key, and the rest."],
      ["notifications", "Notifications and queues", "A text message is a channel of Laravel's notifications."],
      ["tests", "A fake for tests", "Assert what was sent, and turn failures on, one provider at a time."],
      ["custom", "Your own provider", "Failover, templates, and tests work with it too."],
    ],
    index: "The guide",
    guide: "Guide",
    source: "GitHub",
    menuOfPackages: "Packages",
    packages: "All packages",
    family: "A Spirket package",
    brand: "Spirket",
    spirket: "https://spirket.github.io/",
    made: "Made by",
    author: "Morteza Negahi",
    skip: "Skip to content",
    search: "Search",
    searchFor: "Search the guide",
    nothing: "Nothing found.",
    language: "Code in",
    theme: "Switch between light and dark",
    menu: "Menu",
    copy: "Copy",
    copied: "Copied",
    markdown: "Copy as Markdown",
    onPage: "On this page",
    edit: "Edit this page",
    problem: "Report a problem",
    changes: "Changelog",
    note: "Note",
    warning: "Warning",
    previousPage: "Previous",
    nextPage: "Next",
  },
  fa: {
    dir: "rtl",
    url: `${site}fa/`,
    other: { lang: "en", label: "English" },
    title: "ارسال پیامک و کد تأیید در لاراول | Laravel Payamak",
    description:
      "برای ارسال پیامک در لاراول از بین ۱۶ سرویس ایرانی انتخاب کنید. تنظیم الگو، سرویس جایگزین و گزارش تحویل را با مثال‌های PHP، Go و Rust ببینید.",
    titles: {
      install: "نصب Laravel Payamak در PHP، Go یا Rust",
      send: "ارسال پیامک در لاراول",
      providers: "سرویس‌های پیامک ایرانی برای لاراول: کاوه‌نگار، sms.ir، ملی‌پیامک و ۱۳ سرویس دیگر",
      features: "امکانات هر سرویس پیامک ایرانی",
      templates: "پترن پیامک و کد ورود در لاراول",
      database: "نگه داشتن پترن پیامک در دیتابیس",
      accounts: "نگه داشتن حساب سرویس‌های پیامک در دیتابیس",
      calls: "تماس صوتی برای کد ورود",
      reports: "گزارش تحویل پیامک، اعتبار و زمان‌بندی",
      failover: "جایگزین خودکار بین سرویس‌های پیامک",
      errors: "مدیریت خطاهای ارسال پیامک",
      notifications: "نوتیفیکیشن پیامکی و صف در لاراول",
      fake: "سرویس fake پیامک برای زمان توسعه",
      tests: "تست پیامک در لاراول",
      custom: "افزودن سرویس پیامک دلخواه",
      events: "ایونت‌های ارسال و خطای پیامک",
      stored: "ذخیره‌ی پیامک‌های ارسالی در دیتابیس",
      settings: "تنظیمات Laravel Payamak",
      live: "آماده‌سازی Laravel Payamak برای محیط واقعی",
      migrate: "مهاجرت از kavenegar/laravel به Laravel Payamak",
      upgrade: "به‌روزرسانی Laravel Payamak",
      notes: "نکته‌های امنیتی Laravel Payamak",
    },
    summaries: {
      install: "پکیج را به برنامه‌ای در Laravel برای PHP، Laravel Go یا Laravel Rust اضافه و یک سرویس انتخاب کنید.",
      send: "به یک شماره‌ی موبایل ایران پیامک ارسال کنید، یا یک متن را به چند شماره بفرستید.",
      providers: "۱۶ سرویس پشتیبانی‌شده، متغیرهای مورد نیاز هر کدام و روش استفاده از محیط آزمایشی.",
      features: "متن، پترن، تماس صوتی، گزارش تحویل و امکانات دیگر: پکیج با هر یک از ۱۶ سرویس از چه چیزی پشتیبانی می‌کند.",
      templates: "پترن را یک بار با نام دلخواه خود تعریف و از طریق هر سرویسی ارسال کنید.",
      database: "پترن‌ها را از جدول خودتان بخوانید تا مدیر سایت بدون انتشار نسخه‌ی جدید آن‌ها را تغییر دهد.",
      accounts: "سرویس‌ها و کلیدهایشان را از جدول خودتان بخوانید تا هر تغییر از پیام بعدی اعمال شود.",
      calls: "یک متن یا کد ورود را با تماس تلفنی برای مخاطب بخوانید، از طریق نُه سرویس.",
      reports: "رسیدن پیام را بررسی کنید، اعتبار را زیر نظر بگیرید، پیامک‌های دریافتی را بخوانید و متن را زمان‌بندی کنید.",
      failover: "اگر سرویس اول نتواند پیام را ارسال کند، سرویس بعدی آن را ارسال می‌کند، بدون ارسال تکراری.",
      errors: "سه نوع خطای ارسال پیام، زمان بی‌خطر بودن تلاش دوباره و کد هر خطا.",
      notifications: "پیامک را با نوتیفیکیشن‌های لاراول ارسال کنید، همان لحظه یا از صف.",
      fake: "هنگام توسعه چیزی ارسال نکنید و همه‌ی پیام‌ها را در لاگ بخوانید.",
      tests: "پیام‌های ارسال‌شده‌ی برنامه را بررسی کنید و در تست، یک سرویس را وادار به خطا کنید.",
      custom: "سرویسی را که در پکیج نیست اضافه کنید و از آن با جایگزین خودکار، پترن و تست استفاده کنید.",
      events: "به پیام‌های ارسال‌شده، پیام‌های ناموفق و کمبود اعتبار حساب‌ها گوش دهید.",
      stored: "سابقه‌ی پیام‌ها را در یک جدول نگه دارید و آن را به صورت JSON یا در یک صفحه بخوانید.",
      settings: "متغیرهای محیطی و مقادیر پیش‌فرض Laravel Payamak برای تنظیم سرویس پیامک، الگوها و ارسال را ببینید.",
      live: "مواردی که پیش از ارسال پیام به کاربران واقعی بررسی می‌کنید، و محدود کردن کد ورود.",
      migrate: "کد لاراول خود را از پکیج kavenegar/laravel منتقل کنید: کلید API، ارسال پیامک، پترن‌های VerifyLookup و نوتیفیکیشن‌ها.",
      upgrade: "برای ارتقای Laravel Payamak تغییرات ذخیرهٔ پیامک، تنظیمات صندوق ورودی و واحد اعتبار سرویس‌دهنده را مرور کنید.",
      notes: "چه اطلاعاتی در لاگ نمی‌آید، هر سرویس کلید را چگونه دریافت می‌کند و گزارش آسیب‌پذیری.",
    },
    groups: {
      شروع: ["install", "send", "providers", "features"],
      پیام‌ها: ["templates", "database", "accounts", "calls", "reports", "failover", "errors", "notifications"],
      "توسعه و تست": ["fake", "tests", "custom"],
      مرجع: ["events", "stored", "settings", "live", "migrate", "upgrade", "notes"],
    },
    headline: "ارسال پیامک در لاراول با PHP، Go و Rust",
    lead: "یک روش ارسال برای ۱۶ سرویس ایرانی، با جایگزین خودکاری که اگر پیام شاید ارسال شده باشد، متوقف می‌شود.",
    yes: "دارد",
    no: "ندارد",
    only: "فقط سرویس‌هایی که این را دارند",
    shown: "{n} سرویس از {all}",
    start: "شروع با نصب",
    choose: "زبان خود را انتخاب کنید. همه‌ی مثال‌ها با همان زبان نشان داده می‌شوند.",
    sim: {
      title: "رفتار جایگزین خودکار را ببینید",
      message: "کد ورود اول به کاوه‌نگار می‌رود و بعد به sms.ir.",
      ask: "کاوه‌نگار چه پاسخی می‌دهد؟",
      answers: { sent: "کار می‌کند", rejected: "اعتبار ندارد", down: "قطع است", refused: "شماره اشتباه است", lost: "پاسخی نمی‌آید" },
      again: "ارسال تکراری برای این پیام مجاز باشد",
      first: {
        sent: "ارسال شد.",
        rejected: "پیام را رد کرد. سرویس بعدی آن را می‌گیرد.",
        down: "در دسترس نبود. سرویس بعدی پیام را می‌گیرد.",
        refused: "مشکل از شماره است، پس هیچ سرویسی نباید آن را بفرستد.",
        lost: "پاسخی نیامد. شاید ارسال شده باشد، پس سرویس دیگری امتحان نمی‌شود.",
        again: "پاسخی نیامد. ارسال تکراری مجاز است، پس سرویس بعدی پیام را می‌گیرد.",
      },
      second: { sent: "ارسال شد.", idle: "از آن خواسته نشد." },
      result: { first: "ارسال با kavenegar", second: "ارسال با smsir", refused: "ناموفق: شماره را بررسی کنید", lost: "نامشخص: تلاش دوباره شاید پیام را دو بار بفرستد" },
      note: "این کادر فقط قاعده‌ها را نشان می‌دهد و چیزی ارسال نمی‌کند.",
      more: "همه‌ی قاعده‌های جایگزین خودکار",
    },
    add: "به برنامه‌تان اضافه کنید",
    addLead: "یک دستور و سه خط در ‎.env‎. تا پیش از آن، سرویس fake فعال است و چیزی ارسال نمی‌شود.",
    second: "ارسال پیام",
    inbox: {
      title: "کد ورود را بدون گوشی ببینید",
      lead: "با سرویس fake چیزی ارسال نمی‌شود. جدول و صفحه را منتشر کنید تا در زمان توسعه همه‌ی پیام‌ها را همان‌جا بخوانید.",
      more: "انتشار صفحه",
      caption: "تصویری از صفحه‌ای که می‌توانید منتشر کنید",
    },
    with: { title: "با ۱۶ سرویس کار می‌کند", lead: "نام سرویس را در ‎.env‎ بنویسید. کد همان می‌ماند.", more: "هر سرویس چه چیزی لازم دارد", note: "نام‌ها و نشان‌ها متعلق به صاحبانشان است. پکیج با API عمومی این سرویس‌ها کار می‌کند و با همکاری آن‌ها ساخته نشده است." },
    does: "چه کاری می‌کند",
    features: [
      ["providers", "یک روش ارسال برای ۱۶ سرویس", "سرویس را در ‎.env‎ تغییر می‌دهید و کد همان می‌ماند."],
      ["failover", "جایگزین خودکار که خودتان روشن می‌کنید", "پیامی که شاید ارسال شده باشد دوباره فرستاده نمی‌شود."],
      ["templates", "پترن با یک نام", "یک نام دلخواه برای همه‌ی سرویس‌ها، برای کد ورود و سفارش."],
      ["calls", "تماس صوتی", "وقتی پیامک نمی‌رسد، تماس کد ورود را می‌خواند. نُه سرویس آن را دارند."],
      ["reports", "گزارش، اعتبار و زمان‌بندی", "بپرسید پیام رسیده یا نه، و قبل از تمام شدن اعتبار هشدار بگیرید."],
      ["database", "پترن از دیتابیس", "مدیر سایت بدون انتشار نسخه‌ی جدید پترن را تغییر می‌دهد."],
      ["accounts", "حساب‌ها از دیتابیس", "مدیر سایت سرویس یا کلید را تغییر می‌دهد و تغییر از پیام بعدی اعمال می‌شود."],
      ["errors", "یک کد برای هر خطا", "برای اعتبار ناکافی، کلید اشتباه و بقیه، متن و هشدار خودتان را بنویسید."],
      ["notifications", "نوتیفیکیشن و صف", "پیامک یکی از کانال‌های نوتیفیکیشن لاراول است."],
      ["tests", "fake برای تست", "بررسی کنید چه پیامی فرستاده شده، و خطا را برای هر سرویس جدا روشن کنید."],
      ["custom", "سرویس دلخواه", "جایگزین خودکار، پترن و تست با آن هم کار می‌کنند."],
    ],
    index: "راهنما",
    guide: "راهنما",
    source: "گیت‌هاب",
    menuOfPackages: "پکیج‌ها",
    packages: "همه‌ی پکیج‌ها",
    family: "از پکیج‌های اسپرکت",
    brand: "اسپرکت",
    spirket: "https://spirket.github.io/fa/",
    made: "ساخته‌ی",
    author: "مرتضی نگهی",
    skip: "رفتن به محتوا",
    search: "جست‌وجو",
    searchFor: "جست‌وجو در راهنما",
    nothing: "چیزی پیدا نشد.",
    language: "زبان کد",
    theme: "تغییر حالت روشن و تیره",
    menu: "فهرست",
    copy: "کپی",
    copied: "کپی شد",
    markdown: "کپی به‌صورت Markdown",
    onPage: "در این صفحه",
    edit: "ویرایش این صفحه",
    problem: "گزارش مشکل",
    changes: "تغییرات نسخه‌ها",
    note: "نکته",
    warning: "هشدار",
    previousPage: "قبلی",
    nextPage: "بعدی",
  },
};

// The languages of the code, in the order of every menu. A new visitor sees the first one.
const codes = { rust: "Rust", go: "Go", php: "PHP" };
const firstCode = Object.keys(codes)[0];

const escape = (text) => text.replace(/&/g, "&amp;").replace(/</g, "&lt;").replace(/>/g, "&gt;").replace(/"/g, "&quot;");

// Persian text reads from right to left inside code that doesn't, so each piece of it keeps to itself.
const highlight = (source, language) =>
  hljs
    .highlight(source, { language: { sh: "bash" }[language] ?? language })
    .value.replace(/(\/\/ )([^<\n]*[\u0600-\u06ff][^<\n]*)/g, '$1<bdi dir="rtl">$2</bdi>')
    .replace(/(<span class="hljs-string">)([^<]*[\u0600-\u06ff][^<]*)(<\/span>)/g, "$1<bdi>$2</bdi>$3");

const icon = (shape, kind = "") => `<svg class="icon ${kind}" viewBox="0 0 20 20" aria-hidden="true"><path d="${shape}"/></svg>`;
const icons = {
  search: icon("M9 15A6 6 0 1 0 9 3a6 6 0 0 0 0 12Zm4.5-1.5L17 17"),
  theme: icon("M10 17a7 7 0 1 0 0-14v14Zm0 0a7 7 0 0 1 0-14"),
  menu: icon("M3 6h14M3 10h14M3 14h14"),
  copy: icon("M7 7V3h10v10h-4M3 7h10v10H3z"),
  forward: icon("M4 10h12m-5-5 5 5-5 5", "arrow"),
  back: icon("m12 5-5 5 5 5", "arrow"),
};
// The mark of Spirket, and the flags beside the name of the other language, as on spirket.github.io.
const mark = `<svg class="mark" viewBox="0 0 32 32" aria-hidden="true"><path d="M5 3v10c0 8 3 13 8 15M27 3v10c0 8-3 13-8 15"/><path class="day" d="M13.75 7h4.5v13h-4.5z"/></svg>`;
const flags = {
  fa: `<svg class="flag" viewBox="0 0 24 16" aria-hidden="true"><path fill="#239f40" d="M0 0h24v5.4H0z"/><path fill="#fff" d="M0 5.4h24v5.2H0z"/><path fill="#da0000" d="M0 10.6h24V16H0z"/><circle cx="12" cy="8" r="1.5" fill="#da0000"/></svg>`,
  en: `<svg class="flag" viewBox="0 0 24 16" aria-hidden="true"><path fill="#012169" d="M0 0h24v16H0z"/><path stroke="#fff" stroke-width="3.2" d="m0 0 24 16M24 0 0 16"/><path stroke="#c8102e" stroke-width="1.3" d="m0 0 24 16M24 0 0 16"/><path stroke="#fff" stroke-width="5.4" d="M12 0v16M0 8h24"/><path stroke="#c8102e" stroke-width="3.2" d="M12 0v16M0 8h24"/></svg>`,
};

const copyButton = (text) => `<button type="button" class="copy" aria-label="${text.copy}" title="${text.copy}">${icons.copy}</button>`;

function languageSwitch(text, label = "") {
  return `<div class="switch" role="group" aria-label="${text.language}" dir="ltr">${Object.entries(codes)
    .map(([id, title]) => `<button type="button" data-code="${id}">${label}${title}</button>`)
    .join("")}</div>`;
}

// blocks reads the code of a guide: { go, rust, php } for a block in the three languages, or { only, language } for one.
function blocks(source) {
  const found = [];
  const body = source.replace(/(?:```[a-z]+(?: (?:go|rust|php))?\n[^]*?\n```\n*)+/g, (group) => {
    const parts = [...group.matchAll(/```([a-z]+)(?: (go|rust|php))?\n([^]*?)\n```/g)].map(([, language, tab, code]) => ({
      language,
      tab: tab ?? (language in codes ? language : undefined),
      code,
    }));
    // Two of the three languages are tabs too: the third one has nothing to add at that step.
    const tabs = parts.length > 1 && parts.every((part) => part.tab) && new Set(parts.map((part) => part.tab)).size > 1;
    // A language can have more than one file at a step. Its first file goes with the first file of the others,
    // its second with their second, so that the reader sees only the files of the chosen language.
    const rows = [];
    if (tabs) {
      const seen = {};
      for (const part of parts) {
        const at = (seen[part.tab] = (seen[part.tab] ?? -1) + 1);
        (rows[at] ??= Object.assign([], { tabs: true })).push(part);
      }
    }
    return (tabs ? rows : parts.map((part) => [part]))
      .map((members) => {
        found.push(members);
        return `{{code ${found.length - 1}}}\n\n`;
      })
      .join("");
  });

  return { body, found };
}

// A block that starts with its file's name as a comment, such as "// bootstrap/app.go", shows the name above the code.
function named(code) {
  const [, file, rest] = code.match(/^(?:\/\/|#) ((?:[\w.-]+\/)*[\w.-]*\.(?:go|rs|php|env|toml|json))\n([^]*)$/) ?? [];
  return file ? [` data-file="${file}"`, rest] : ["", code];
}

// head is the bar above a block of code, with a tab for each language that the block has.
const head = (ids, text) =>
  `<div class="head" role="group" aria-label="${text.language}">${ids.map((id) => `<button type="button" data-code="${id}">${codes[id]}</button>`).join("")}</div>`;

function figure(members, text) {
  if (members.length === 1 && !members.tabs) {
    const [{ language, code }] = members;
    const [file, rest] = named(code);
    return `<figure class="code prompt" dir="ltr"><pre tabindex="0"${file}><code>${highlight(rest, language)}</code></pre>${copyButton(text)}</figure>`;
  }
  const panels = Object.keys(codes).filter((id) => members.some((member) => member.tab === id)).map((id) => {
    const { language, code } = members.find((member) => member.tab === id);
    const [file, rest] = named(code);
    return `<pre class="${id}" tabindex="0"${file}><code>${highlight(rest, language)}</code></pre>`;
  });

  return `<figure class="code" dir="ltr">${head(Object.keys(codes).filter((id) => members.some((member) => member.tab === id)), text)}${panels.join("")}${copyButton(text)}</figure>`;
}

// anchor is the name that GitHub gives a heading, which the links of the English guide use.
const anchor = (title) => title.toLowerCase().replace(/[^a-z0-9 -]/g, "").replace(/ /g, "-");

// pagesOf splits a guide at its "##" headings. The Persian guide names each heading in the line before it.
function pagesOf(id) {
  const text = languages[id];
  const source = fs
    .readFileSync(path.join(repo, guides[id]), "utf8")
    .replace(/^<\/?div[^>]*>\n/gm, "")
    .replace(/^<a name="([^"]+)"><\/a>\n\n(#+ .*)$/gm, "$2 {#$1}");
  const found = source
    .split(/^(?=## )/m)
    .slice(2, -1)
    .map((part) => {
      const [, title, name = anchor(title), body] = part.match(/^## (.*?)(?: \{#([^}]+)\})?\n([^]*)$/);
      return { title, name, body };
    });
  if (found.length !== order.length) throw new Error(`${guides[id]} has ${found.length} pages, and the site has ${order.length}`);
  // A link to a heading of the guide becomes a link to its page.
  const pageOf = Object.fromEntries(found.map(({ name }, at) => [name, order[at]]));
  // A link to a "###" heading goes to that heading on its page.
  const partOf = Object.fromEntries(
    found.flatMap(({ body }, at) =>
      [...body.matchAll(/^### (.*?)(?: \{#([^}]+)\})?$/gm)].map(([, heading, name = anchor(heading)], part) => [name, `../${order[at]}/#${(parts[order[at]] ?? [])[part]}`]),
    ),
  );
  const pages = found.map(({ title, body }, at) => {
    const names = [...(parts[order[at]] ?? [])];
    return {
      id: order[at],
      title,
      summary: text.summaries[order[at]],
      body: body
        .replace(/\]\(#([^)]+)\)/g, (_, name) => {
          if (partOf[name]) return `](${partOf[name]})`;
          if (!pageOf[name]) throw new Error(`${guides[id]} links to #${name}, which is no page`);
          return `](../${pageOf[name]}/)`;
        })
        .replace(/^### (.*?)(?: \{#[^}]+\})?$/gm, (_, heading) => {
          if (!names.length) throw new Error(`"${heading}" in ${guides[id]} needs a name in parts`);
          return `### ${heading} {#${names.shift()}}`;
        }),
    };
  });

  return Object.entries(text.groups).flatMap(([group, members]) => members.map((member) => ({ group, ...pages.find((page) => page.id === member) })));
}

// who is a provider as a reader knows it: its logo, its name in the page's language, and the name that goes in .env.
function who(id, text) {
  const [, en, fa] = providers.find(([name]) => name === id) ?? [];
  return en && `<span class="who"><img src="${text.dir === "rtl" ? "../../" : "../"}images/providers/${id}.webp" alt="" width="32" height="32" loading="lazy"><span><strong>${text.dir === "rtl" ? fa : en}</strong><code dir="ltr">${id}</code></span></span>`;
}

// withNames puts that in the first cell of each row of a plain table that begins with a provider's name.
function withNames(table, text) {
  // Each cell knows the name of its column, which a phone shows where the head of the table doesn't fit.
  const labels = [...table.matchAll(/<th[^>]*>([^]*?)<\/th>/g)].map(([, label]) => label.replace(/<[^>]+>/g, ""));
  const labelled = table.replace(/<tr>\s*((?:<td[^>]*>[^]*?<\/td>\s*)+)<\/tr>/g, (_, row) => {
    let at = 0;
    return `<tr>${row.replace(/<td([^>]*)>/g, (_, rest) => `<td${rest} data-label="${escape(labels[at++] ?? "")}">`)}</tr>`;
  });
  // A cell that has only providers' names shows each of them with its logo.
  const listed = labelled.replace(/<td([^>]*)>((?:<code>[a-z]+<\/code>(?:[,،] )?){2,})<\/td>/g, (cell, rest, codes) => {
    const ids = [...codes.matchAll(/<code>([a-z]+)</g)].map(([, id]) => id);
    return ids.every((id) => who(id, text)) ? `<td${rest}><div class="group">${ids.map((id) => who(id, text)).join("")}</div></td>` : cell;
  });
  return listed.replace(/<tr>(\s*)<td([^>]*)><code>([a-z]+)<\/code><\/td>/g, (row, space, rest, id) => (who(id, text) ? `<tr>${space}<th scope="row"${rest}>${who(id, text)}</th>` : row));
}

// ticks makes a table of providers and what each can do easy to scan: a logo and a name for each provider,
// a mark in place of "✓" and "—", and the column's name in each cell, which a phone shows in place of the head.
function ticks(table, text) {
  const labels = [...table.matchAll(/<th[^>]*>([^]*?)<\/th>/g)].map(([, label]) => label.replace(/<[^>]+>/g, ""));
  const body = table.replace(/<tr>\s*((?:<td[^>]*>[^]*?<\/td>\s*)+)<\/tr>/g, (_, row) => {
    const cells = [...row.matchAll(/<td[^>]*>([^]*?)<\/td>/g)].map(([, cell]) => cell.trim());
    const [, id] = cells[0].match(/^<code>([a-z]+)<\/code>$/) ?? [];
    const head = who(id, text)
      ? `<th scope="row">${who(id, text)}</th>`
      : `<th scope="row">${cells[0]}</th>`;
    const rest = cells.slice(1).map((cell, at) => {
      const label = ` data-label="${escape(labels[at + 1])}"`;
      const more = cell.replace(/^[✓—]\s*/, "");
      if (cell.startsWith("✓")) return `<td class="yes"${label}><span class="tick"><svg class="icon" viewBox="0 0 20 20" aria-hidden="true"><path d="m4 10.5 4 4 8-9"/></svg><span class="unseen">${text.yes}</span></span>${more ? `<span class="more">${more}</span>` : ""}</td>`;
      if (cell.startsWith("—")) return `<td class="no"${label}><span class="tick"><svg class="icon" viewBox="0 0 20 20" aria-hidden="true"><path d="m5.5 5.5 9 9m0-9-9 9"/></svg></span><span class="unseen">${text.no}</span></td>`;
      return `<td class="some"${label}><span class="more">${cell}</span></td>`;
    });
    return `<tr>${head}${rest.join("")}</tr>`;
  });

  return `<div class="ticks" data-only="${escape(text.only)}" data-shown="${escape(text.shown)}"><div class="table" tabindex="0">${body}</div></div>`;
}

function article(page, text) {
  const contents = [];
  const { body: source, found } = blocks(page.body);
  const body = marked
    .parse(source)
    // "> [!NOTE]" and "> [!WARNING]", as GitHub writes them.
    .replace(/<blockquote>\s*<p>\[!(NOTE|WARNING|CAUTION)\]\s*([^]*?)<\/blockquote>/g, (_, mark, rest) => {
      const kind = mark === "NOTE" ? "note" : "warning";
      return `<div class="callout ${kind}" role="note"><strong>${text[kind]}</strong><p>${rest}</div>`;
    })
    .replace(/<h3>(.*?) \{#([a-z-]+)\}<\/h3>/g, (_, title, anchor) => {
      contents.push({ title, anchor });
      return `<h2 id="${anchor}"><a href="#${anchor}">${title}</a></h2>`;
    })
    .replace(/<p>\{\{code (\d+)\}\}<\/p>/g, (_, at) => figure(found[at], text))
    .replace(/<table>[^]*?<\/table>/g, (table) => (table.includes("✓") ? ticks(table, text) : `<div class="table names" tabindex="0">${withNames(table, text)}</div>`))
    // Where the text says what a mark of the table means, it shows the mark as the table draws it.
    .replace(/(^|[\s>])(?:<strong>([✓—])<\/strong>|([✓—])(?=\s(?:means|یعنی)))/gm, (_, before, bold, plain) => {
      const [name, label, path] = (bold ?? plain) === "✓" ? ["yes", text.yes, "m4 10.5 4 4 8-9"] : ["no", text.no, "m5.5 5.5 9 9m0-9-9 9"];
      return `${before}<span class="mark ${name}" role="img" aria-label="${label}"><svg class="icon" viewBox="0 0 20 20" aria-hidden="true"><path d="${path}"/></svg></span>`;
    });
  if (/\{\{|\{#/.test(body)) throw new Error(`${page.id} has a mark that wasn't replaced`);

  return {
    contents,
    // A slug in Persian letters reads from right to left, and everything else in code from left to right.
    body: body.replace(/<code>([^<]*)/g, (_, code) => `<code dir="${/[\u0600-\u06ff]/.test(code) && !/[A-Za-z]/.test(code) ? "rtl" : "ltr"}">${code}`),
  };
}

// markdown is the page for a reader that isn't a browser.
const markdown = (page, text) =>
  `# ${text.titles[page.id]}\n\n${page.summary}\n${page.body.replace(/\]\(\.\.\/([a-z]+)\/\)/g, "](../$1/index.md)").replace(/^### (.*?) \{#[a-z-]+\}$/gm, "## $1").replace(/^```([a-z]+) (?:go|rust|php)$/gm, "```$1")}`;

// sections are what the search looks through: each part of a page, without its marks.
function sections(page, body) {
  return body
    .split(/(?=<h2 id=")/)
    .map((part) => {
      const heading = part.match(/^<h2 id="([a-z-]+)"><a[^>]*>(.*?)<\/a><\/h2>/);
      const plain = part
        .slice(heading?.[0].length ?? 0)
        .replace(/<\/(p|td|th|li|pre|h2)>|<\/code>(?=<code)/g, " ")
        .replace(/<[^>]+>/g, "")
        .replace(/&lt;/g, "<")
        .replace(/&gt;/g, ">")
        .replace(/&quot;/g, '"')
        .replace(/&#(?:39|x27);/g, "'")
        .replace(/&amp;/g, "&")
        .replace(/\s+/g, " ")
        .trim();
      return {
        page: page.title,
        title: heading?.[2].replace(/<[^>]+>/g, "") ?? "",
        url: `${page.id}/${heading ? `#${heading[1]}` : ""}`,
        text: heading ? plain : `${page.summary} ${plain}`,
      };
    })
    .filter(({ text }) => text);
}

// linked is what search engines read about a page: https://schema.org in JSON-LD.
function linked(id, at, title, description) {
  const text = languages[id];
  const author = { "@type": "Person", "@id": `${person}#person`, name: languages.en.author, alternateName: languages.fa.author, url: person };
  const source = {
    "@type": "SoftwareSourceCode",
    "@id": `${site}#package`,
    name,
    alternateName: ["Laravel Payamak", "Laravel Iranian SMS", "پیامک لاراول"],
    description: languages.en.description,
    url: site,
    codeRepository: repository,
    programmingLanguage: Object.values(codes),
    license: "https://opensource.org/license/mit",
    author,
  };
  const graph = at
    ? [
        { "@type": "TechArticle", headline: title, description, inLanguage: id, url: `${text.url}${at}`, author, about: { "@id": source["@id"] }, isPartOf: { "@id": `${text.url}#site` } },
        {
          "@type": "BreadcrumbList",
          itemListElement: [
            { "@type": "ListItem", position: 1, name, item: text.url },
            { "@type": "ListItem", position: 2, name: title, item: `${text.url}${at}` },
          ],
        },
      ]
    : [{ "@type": "WebSite", "@id": `${text.url}#site`, name, alternateName: text.title, url: text.url, inLanguage: id }, source];

  return JSON.stringify({ "@context": "https://schema.org", "@graph": graph }).replace(/</g, "\\u003c");
}

// footer has the author, and the ways into the project.
function footer(id) {
  const text = languages[id];

  return `<footer><a class="family" href="${text.spirket}">${text.family}</a><span>${text.made} <a href="${person}" rel="author">${text.author}</a></span><a href="${text.spirket}packages/">${text.packages}</a><a href="${repository}">${text.source}</a><a href="${repository}/blob/main/LICENSE">MIT</a></footer>`;
}

function layout(id, { at = "", title, headline = title, description, kind, main }) {
  const text = languages[id];
  const up = "../".repeat((id === "fa") + (at !== ""));
  const home = at ? "../" : "./";
  // The way to the other language is in the bar, and in the menu of a narrow screen.
  const other = `<a class="other" href="${up}${text.other.lang === "fa" ? "fa/" : ""}${at || (text.other.lang === "fa" ? "" : "./")}" lang="${text.other.lang}" hreflang="${text.other.lang}">${flags[text.other.lang]}${text.other.label}</a>`;

  return `<!doctype html>
<html lang="${id}" dir="${text.dir}" data-code="${firstCode}">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <title>${title}</title>
  <meta name="description" content="${escape(description)}">
  <meta name="author" content="${text.author}">
  <link rel="canonical" href="${text.url}${at}">
  <link rel="alternate" hreflang="en" href="${languages.en.url}${at}">
  <link rel="alternate" hreflang="fa" href="${languages.fa.url}${at}">
  <link rel="alternate" hreflang="x-default" href="${languages.en.url}${at}">
  <meta name="robots" content="max-image-preview:large">
  <meta property="og:type" content="${at ? "article" : "website"}">
  <meta property="og:site_name" content="${name}">
  <meta property="og:locale" content="${id === "fa" ? "fa_IR" : "en_US"}">
  <meta property="og:locale:alternate" content="${id === "fa" ? "en_US" : "fa_IR"}">
  <meta property="og:title" content="${escape(title)}">
  <meta property="og:description" content="${escape(description)}">
  <meta property="og:url" content="${text.url}${at}">
  <meta property="og:image" content="${site}images/social.jpg">
  <meta property="og:image:width" content="1280">
  <meta property="og:image:height" content="640">
  <meta property="og:image:alt" content="${escape(text.title)}">
  <meta name="twitter:card" content="summary_large_image">
  <link rel="alternate" type="text/markdown" href="${text.url}${at}index.md">
  <script type="application/ld+json">${linked(id, at, headline, description)}</script>
  <link rel="icon" href="${up}images/icon.svg" type="image/svg+xml">
  <link rel="preload" href="${up}fonts/${id === "fa" ? "vazirmatn-arabic" : "schibsted-grotesk"}.woff2" as="font" type="font/woff2" crossorigin>
  <link rel="stylesheet" href="${up}style.css?v=${version}">
  <script src="https://spirket.github.io/assets/packages-menu.js" defer></script>
  <script>try { document.documentElement.dataset.theme = localStorage.getItem("theme") ?? ""; const code = new URLSearchParams(location.search).get("code") ?? localStorage.getItem("code"); document.documentElement.dataset.code = ${JSON.stringify(Object.keys(codes)).replace(/"/g, "'")}.includes(code) ? code : "${firstCode}"; } catch {}</script>
  <script src="${up}site.js?v=${version}" defer></script>
</head>
<body class="${kind}" data-home="${home}">
  <a class="skip" href="#content">${text.skip}</a>
  <header class="bar">
    <div class="inner">
      <div class="names"><a class="brand" href="${text.spirket}">${mark}<span>${text.brand}</span></a><i aria-hidden="true">/</i><a class="name" href="${home}" dir="ltr">${name}</a></div>
      <nav>
        <a href="${home}install/"${kind === "docs" ? ' aria-current="true"' : ""}>${text.guide}</a>
        <a href="${repository}">${text.source}</a>
        <spirket-packages lang="${id}" current="${name}"><a href="${text.spirket}packages/">${text.menuOfPackages}</a></spirket-packages>
      </nav>
      <div class="tools">
        <button type="button" class="search" aria-label="${text.search}">${icons.search}<span>${text.search}</span><kbd aria-hidden="true">/</kbd></button>
        <div class="code-in"><span>${text.language}</span>${languageSwitch(text)}</div>
        <button type="button" class="theme" aria-label="${text.theme}">${icons.theme}</button>
        ${other}
        ${kind === "docs" ? `<button type="button" class="menu" aria-expanded="false" aria-controls="menu" aria-label="${text.menu}">${icons.menu}</button>` : ""}
      </div>
    </div>
  </header>
${main.replace("<!--other-->", other)}
  <p class="unseen" role="status" data-copied="${text.copied}"></p>
  <dialog class="finder" aria-label="${text.searchFor}" data-nothing="${text.nothing}">
    <form method="dialog">${icons.search}<input type="search" placeholder="${text.searchFor}" aria-label="${text.searchFor}" autocomplete="off"><button aria-label="Esc">Esc</button></form>
    <ol></ol>
  </dialog>
</body>
</html>
`;
}

function homePage(id, pages) {
  const text = languages[id];
  const { sim, inbox } = text;
  const code = (page, at) => blocks(pages.find((one) => one.id === page).body).found[at];
  const guide = Object.keys(text.groups)
    .map((group) => {
      const items = pages.filter((page) => page.group === group).map((page) => `<li><a href="${page.id}/">${page.title}</a></li>`);
      return `<div><h3>${group}</h3><ul>${items.join("")}</ul></div>`;
    })
    .join("\n        ");
  const features = text.features
    .map(([page, title, line]) => `<li><a href="${page}/"><strong>${title}</strong><span>${line}</span></a></li>`)
    .join("\n        ");
  const install = Object.entries(commands)
    .map(([tab, command]) => `<code class="${tab}">${escape(command)}</code>`)
    .join("");
  // The box opens on an answer that shows failover at work. site.js draws the others from data-words.
  const answers = Object.entries(sim.answers)
    .map(([answer, label]) => `<button type="button" data-answer="${answer}" aria-pressed="${answer === "rejected"}">${label}</button>`)
    .join("");
  const words = escape(JSON.stringify({ first: sim.first, second: sim.second, result: sim.result }));
  const message = (to, status, provider, time, body) =>
    `<li><p class="about"><strong>${to}</strong><span class="${status}">${status}</span><span>${provider}</span><time>${time} UTC</time></p>${body}</li>`;

  return layout(id, {
    title: text.title,
    description: text.description,
    kind: "home",
    main: `  <main id="content">
    <section class="hero">
      <div class="promise">
        <h1>${text.headline}</h1>
        <p>${text.lead}</p>
        <a class="button" href="install/">${text.start}${icons.forward}</a>
      </div>
      <form class="demo sim" data-words="${words}">
        <h2>${sim.title}</h2>
        <p class="about">${sim.message}</p>
        <p class="env" dir="ltr"><code>PAYAMAK_PROVIDER=kavenegar</code><code>PAYAMAK_FAILOVER=smsir</code></p>
        <fieldset>
          <legend>${sim.ask}</legend>
          <div class="titles">${answers}</div>
          <label class="again"><input type="checkbox" name="again" disabled><span>${sim.again}</span></label>
        </fieldset>
        <div class="results" aria-live="polite">
          <ol class="tries">
            <li data-state="rejected"><code dir="ltr">kavenegar</code><span>${sim.first.rejected}</span></li>
            <li data-state="sent"><code dir="ltr">smsir</code><span>${sim.second.sent}</span></li>
          </ol>
          <p class="outcome" data-state="sent">${sim.result.second}</p>
        </div>
        <p class="guess">${sim.note} <a href="failover/">${sim.more}</a></p>
      </form>
    </section>
    <section class="day add">
      <div>
        <h2>${text.add}</h2>
        <p>${text.addLead}</p>
        <p class="more"><a href="install/">${text.start}${icons.forward}</a><a href="send/">${text.second}${icons.forward}</a></p>
      </div>
      <div class="try">
        <p>${text.choose}</p>
        ${languageSwitch(text, "Laravel ")}
        <div class="command" dir="ltr">${install}${copyButton(text)}</div>
        ${figure(code("send", 0), text)}
      </div>
    </section>
    <section class="does works">
      <h2>${text.with.title}</h2>
      <p class="lead">${text.with.lead} <a href="providers/">${text.with.more}${icons.forward}</a></p>
      <ul>
        ${providers.map(([name, en, fa]) => `<li><img src="${id === "fa" ? "../" : ""}images/providers/${name}.webp" width="44" height="44" alt="" loading="lazy"><span><strong>${id === "fa" ? fa : en}</strong><code dir="ltr">${name}</code></span></li>`).join("\n        ")}
      </ul>
      <p class="honest">${text.with.note}</p>
    </section>
    <section class="does">
      <h2>${text.does}</h2>
      <ul>
        ${features}
      </ul>
    </section>
    <section class="day add">
      <div>
        <h2>${inbox.title}</h2>
        <p>${inbox.lead}</p>
        <p class="more"><a href="stored/">${inbox.more}${icons.forward}</a></p>
      </div>
      <figure class="inbox" dir="ltr" lang="en">
        <p class="address" aria-hidden="true">localhost:8000/payamak/page</p>
        <div class="paper">
          <strong>Text messages</strong>
          <ul>
            ${message("09121234567", "sent", "fake", "2026-12-26 09:41:07", `<p>Template <strong>login</strong></p><p>{&quot;code&quot;:&quot;4821&quot;}</p>`)}
            ${message("09121234567", "sent", "fake", "2026-12-26 09:38:52", `<p dir="auto" lang="fa">سفارش شما ارسال شد.</p>`)}
          </ul>
        </div>
        <figcaption dir="${text.dir}" lang="${id}">${inbox.caption}</figcaption>
      </figure>
    </section>
    <section class="index" id="guide">
      <h2>${text.index}</h2>
      <div>
        ${guide}
      </div>
    </section>
    ${footer(id)}
  </main>`,
  });
}

function docsPage(id, pages, index) {
  const text = languages[id];
  const page = pages[index];
  const { contents, body } = article(page, text);
  const menu = Object.keys(text.groups)
    .map((group) => {
      const items = pages
        .filter((one) => one.group === group)
        .map((one) => `<li><a href="../${one.id}/"${one === page ? ' aria-current="page"' : ""}>${one.title}</a></li>`);
      return `<strong>${group}</strong><ul>${items.join("")}</ul>`;
    })
    .join("\n        ");
  const toc = contents.map(({ title, anchor }) => `<li><a href="#${anchor}">${title}</a></li>`).join("");
  const step = (one, label, kind) =>
    one ? `<a class="${kind}" href="../${one.id}/"><span>${label}</span><strong>${one.title}</strong></a>` : "<span></span>";

  return layout(id, {
    at: `${page.id}/`,
    title: `${text.titles[page.id]} | Laravel Payamak`,
    headline: text.titles[page.id],
    description: page.summary,
    kind: "docs",
    main: `  <div class="columns">
    <aside id="menu">
      <p class="ways"><a class="all" href="${text.spirket}packages/">${icons.back}${text.packages}</a><!--other--></p>
      <nav aria-label="${text.guide}">
        ${menu}
      </nav>
    </aside>
    <main id="content">
      <p class="crumb"><a href="../" dir="ltr">laravel-payamak</a><i aria-hidden="true">/</i><span>${page.group}</span></p>
      <h1>${text.titles[page.id]}</h1>
      <p class="lead">${page.summary}</p>
      ${contents.length > 1 ? `<details class="jump"><summary>${text.onPage}</summary><ul>${toc}</ul></details>` : ""}
      <div class="text">
${body}
      </div>
      <p class="help"><a href="${repository}/edit/main/${guides[id]}">${text.edit}</a><a href="${repository}/issues/new?title=${encodeURIComponent(`Docs: ${page.id}`)}">${text.problem}</a><a href="${repository}/blob/main/CHANGELOG.md">${text.changes}</a></p>
      <nav class="steps" aria-label="${text.previousPage} / ${text.nextPage}">${step(pages[index - 1], text.previousPage, "previous")}${step(pages[index + 1], text.nextPage, "next")}</nav>
      ${footer(id)}
    </main>
    <div class="side">
      <button type="button" class="markdown">${icons.copy}<span>${text.markdown}</span></button>
      ${contents.length > 1 ? `<nav class="toc" aria-label="${text.onPage}"><strong>${text.onPage}</strong><ul>${toc}</ul></nav>` : ""}
    </div>
  </div>`,
  });
}

const addresses = [""];
const index = [];
for (const id of Object.keys(languages)) {
  const text = languages[id];
  const root = id === "en" ? docs : path.join(docs, id);
  const pages = pagesOf(id);
  // A Latin word in a Persian line is written between two left-to-right marks. Beside a dot or a dash a browser
  // doesn't obey them, so in a page they become an element that keeps the word's own order.
  const isolate = (html) => html.replace(/(<(script|style|title)\b[\s\S]*?<\/\2>)|(<[^>]*>)|\u200e([^\u200e<>]{1,40})\u200e/g, (all, block, name, tag, word) => block ?? tag ?? `<bdi dir="ltr">${word}</bdi>`);
  const write = (file, content) => {
    fs.mkdirSync(path.dirname(path.join(root, file)), { recursive: true });
    fs.writeFileSync(path.join(root, file), file.endsWith(".html") ? isolate(content) : content);
  };
  const list = pages.map((page) => `- [${text.titles[page.id]}](${text.url}${page.id}/index.md): ${page.summary}`).join("\n");

  write("index.html", homePage(id, pages));
  write("index.md", `# ${text.title}\n\n${text.description}\n\n${text.lead}\n\n${list}\n`);
  pages.forEach((page, at) => {
    write(`${page.id}/index.html`, docsPage(id, pages, at));
    write(`${page.id}/index.md`, markdown(page, text));
    if (id === "en") addresses.push(`${page.id}/`);
  });
  index.push(`## ${text.index}\n\n${list}`);
  write("search.json", JSON.stringify(pages.flatMap((page) => sections(page, article(page, text).body))));
}

// llms.txt lists the pages for language models, as https://llmstxt.org describes.
fs.writeFileSync(
  path.join(docs, "llms.txt"),
  `# ${name}\n\n> ${languages.en.description}\n\n${index.join("\n\n")}\n\n## Source\n\n- [Repository](${repository})\n- Author: ${languages.en.author}\n`,
);

const alternates = (at) =>
  [
    ["en", languages.en.url],
    ["fa", languages.fa.url],
    ["x-default", languages.en.url],
  ]
    .map(([language, url]) => `    <xhtml:link rel="alternate" hreflang="${language}" href="${url}${at}"/>`)
    .join("\n");
fs.writeFileSync(
  path.join(docs, "sitemap.xml"),
  `<?xml version="1.0" encoding="UTF-8"?>
<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9" xmlns:xhtml="http://www.w3.org/1999/xhtml">
${Object.values(languages)
  .flatMap(({ url }) => addresses.map((at) => `  <url>\n    <loc>${url}${at}</loc>\n${alternates(at)}\n  </url>`))
  .join("\n")}
</urlset>
`,
);

// GitHub Pages shows 404.html at any depth, so its links are whole addresses.
fs.writeFileSync(
  path.join(docs, "404.html"),
  `<!doctype html>
<html lang="en">
<head>
  <meta charset="utf-8">
  <meta name="viewport" content="width=device-width, initial-scale=1">
  <meta name="robots" content="noindex">
  <title>Page not found | Laravel Payamak</title>
  <link rel="icon" href="${site}images/icon.svg" type="image/svg+xml">
  <link rel="stylesheet" href="${site}style.css?v=${version}">
</head>
<body class="lost">
  <main>
    <h1>This page was not sent</h1>
    <p><a class="button" href="${site}">Go to the first page${icons.forward}</a></p>
    <p lang="fa" dir="rtl"><a href="${languages.fa.url}">این صفحه وجود ندارد. رفتن به صفحه‌ی اول</a></p>
  </main>
</body>
</html>
`,
);
