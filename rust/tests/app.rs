use std::collections::BTreeMap;
use std::sync::{Arc, Mutex};

use laravel::db;
use laravel::event::Event;
use laravel::foundation::ApplicationBuilder;
use laravel::notification::{self, Receives};
use laravel::testing::prelude::*;
use laravel::time::{Dates, Timestamp, ToSpan};
use laravel_payamak::{
    Account, Attempt, Balance, CreditLow, Delivery, DeliveryStatus, Error, Failure, FindAccounts, FindTemplate,
    Message, MessageFailed, MessageSent, Payamak, PayamakConfig, PayamakServiceProvider, Provider, ProviderError,
    Receipt, ReceivedMessage, Template, credit, credits, fake, received, status, to, to_many,
};
use serde::{Deserialize, Serialize};
use serde_json::{Value, json};

struct MyPanel;

impl Provider for MyPanel {
    async fn send(&self, delivery: &Delivery) -> Result<String, ProviderError> {
        match delivery.text.as_str() {
            "refused" => Err(ProviderError::Refused("blocked".into())),
            "no money" => Err(ProviderError::Rejected(Failure::NoCredit, "no money".into())),
            _ => Ok(format!("g-{}", delivery.to)),
        }
    }
}

struct MyCalls;

impl Provider for MyCalls {
    const CALLS: bool = true;

    async fn send(&self, delivery: &Delivery) -> Result<String, ProviderError> {
        Ok(format!(
            "{} {}",
            if delivery.voice { "call" } else { "text" },
            delivery.text
        ))
    }
}

struct MyTemplates;

impl FindTemplate for MyTemplates {
    async fn find(&self, name: &str) -> laravel::Result<BTreeMap<String, Template>> {
        Ok(match name {
            "login" => [("smsir".to_owned(), Template::text("table {code}"))].into(),
            "wrong" => [("smsir".to_owned(), Template::id("letters"))].into(),
            "broken" => return Err(laravel::Error::msg("the database is down")),
            _ => BTreeMap::new(),
        })
    }
}

fn configure(envs: &[(&str, &str)]) -> ApplicationBuilder {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([("DATABASE_URL", "sqlite::memory:")])
        .with_envs(envs.iter().copied())
        .with_providers(|providers| {
            providers.add(PayamakServiceProvider::new().with_provider("mypanel", MyPanel));
        })
}

const FAILOVER: [(&str, &str); 4] = [
    ("PAYAMAK_PROVIDER", "kavenegar"),
    ("PAYAMAK_FAILOVER", "smsir"),
    ("KAVENEGAR_API_KEY", "a"),
    ("SMSIR_API_KEY", "b"),
];

laravel::db::migrations!(fn migrations = "database/migrations");

/// An application with the published migrations and a route of its own for the inbox.
fn with_inbox() -> Application {
    configure(&[("PAYAMAK_STORE", "true")])
        .with_migrations(migrations())
        .with_routing(|routing, _| {
            routing.web(|route| {
                route.get("/payamak", laravel_payamak::inbox);
            });
        })
        .refresh_database()
        .create()
}

fn without_inbox() -> Application {
    configure(&[("APP_ENV", "local"), ("PAYAMAK_STORE", "true")]).create()
}

fn failing() -> Application {
    configure(&[("PAYAMAK_FAKE_RESULT", "failed"), ("PAYAMAK_STORE", "true")])
        .with_migrations(migrations())
        .refresh_database()
        .create()
}

fn unconfirmed() -> Application {
    configure(&[("PAYAMAK_FAKE_RESULT", "unconfirmed"), ("PAYAMAK_STORE", "true")])
        .with_migrations(migrations())
        .refresh_database()
        .create()
}

fn custom() -> Application {
    configure(&[("PAYAMAK_PROVIDER", "mypanel")])
        .with_migrations(migrations())
        .refresh_database()
        .create()
}

fn custom_that_stores() -> Application {
    configure(&[("PAYAMAK_PROVIDER", "mypanel"), ("PAYAMAK_STORE", "true")])
        .with_migrations(migrations())
        .refresh_database()
        .create()
}

fn without_a_table() -> Application {
    configure(&[("PAYAMAK_STORE", "true")]).create()
}

fn with_failover() -> Application {
    configure(&FAILOVER)
        .with_config(|config, _| {
            config.section_mut::<PayamakConfig>().templates = [
                (
                    "order".to_owned(),
                    [
                        ("kavenegar".to_owned(), Template::id("order")),
                        ("smsir".to_owned(), Template::id("12").params(["NAME=name"])),
                    ]
                    .into(),
                ),
                (
                    "nik".to_owned(),
                    [("niksms".to_owned(), Template::text("{code}"))].into(),
                ),
                (
                    "text".to_owned(),
                    [("kavenegar".to_owned(), Template::text("{name} {code}"))].into(),
                ),
            ]
            .into();
        })
        .create()
}

async fn statuses() -> Vec<String> {
    db::table("payamak_messages")
        .order_by("id")
        .pluck("status")
        .await
        .unwrap()
}

#[laravel::test(app = with_inbox)]
async fn the_inbox_answers_in_json(app: Application) -> laravel::Result<()> {
    app.get("/payamak").await.assert_ok().assert_see(r#"{"data":[]}"#);

    let receipt = to("۰۹۱۲ ۱۲۳ ۴۵۶۷").send("سلام <b>علی</b>").await?;
    assert_eq!(receipt.provider, "fake");
    assert!(!receipt.id.is_empty());
    let called = to("09351234567").call_template("login", [("code", 4821)]).await?;

    let answer = app.get("/payamak").await;
    answer
        .assert_ok()
        .assert_header("content-type", "application/json")
        .assert_header("cache-control", "no-store");
    let mut messages: Value = answer.json();
    for message in messages["data"].as_array_mut().unwrap() {
        let at = message.as_object_mut().unwrap().remove("created_at").unwrap();
        let at = at.as_str().unwrap();
        assert!(
            at.len() == 20 && at.ends_with('Z') && at.parse::<Timestamp>().is_ok(),
            "{at}"
        );
    }
    assert_eq!(
        messages,
        json!({ "data": [
            {
                "id": 2, "to": "09351234567", "text": null, "template": "login", "vars": { "code": "4821" }, "voice": true,
                "status": "sent", "provider": "fake", "provider_id": called.id, "error": null,
            },
            {
                "id": 1, "to": "09121234567", "text": "سلام <b>علی</b>", "template": null, "vars": null, "voice": false,
                "status": "sent", "provider": "fake", "provider_id": receipt.id, "error": null,
            },
        ] })
    );

    Ok(())
}

#[laravel::test(app = without_inbox)]
async fn the_package_adds_no_route_or_migration(app: Application) {
    app.get("/payamak").await.assert_not_found();
    app.command("migrate --force").await;

    assert!(db::table("payamak_messages").count().await.is_err());
}

#[tokio::test]
async fn publishing() {
    let base = std::env::temp_dir().join(format!("payamak-publish-{}", std::process::id()));
    std::fs::create_dir_all(&base).unwrap();
    let app = Application::configure()
        .for_testing(&base)
        .with_providers(|providers| {
            providers.add(PayamakServiceProvider::new());
        })
        .create();
    let own = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));

    app.command("payamak:publish migrations").await.assert_successful();
    app.command("payamak:publish views").await.assert_successful();
    let page = base.join("resources/views/payamak/inbox.html");
    assert_eq!(
        std::fs::read_to_string(&page).unwrap(),
        include_str!("../src/inbox.html")
    );
    let mut count = 0;
    for file in std::fs::read_dir(own.join("database/migrations")).unwrap() {
        let file = file.unwrap();
        let copy = base.join("database/migrations").join(file.file_name());
        assert_eq!(std::fs::read(copy).unwrap(), std::fs::read(file.path()).unwrap());
        count += 1;
    }
    assert_eq!(count, 2);

    // The application's own copy stays as it is.
    std::fs::write(&page, "mine").unwrap();
    app.command("payamak:publish views").await.assert_successful();
    assert_eq!(std::fs::read_to_string(&page).unwrap(), "mine");
    std::fs::remove_dir_all(&base).unwrap();
}

#[test]
fn the_page_is_the_same_in_every_package() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("..");
    for path in ["inbox.html", "php/resources/views/inbox.blade.php"] {
        assert_eq!(
            std::fs::read_to_string(root.join(path)).unwrap(),
            include_str!("../src/inbox.html")
        );
    }
}

#[laravel::test(app = failing)]
async fn the_fake_provider_can_fail(_app: Application) {
    let error = to("09121234567").send("سلام").await.unwrap_err();

    assert!(
        matches!(error, Error::Failed { recipient: false, .. }) && !error.is_permanent(),
        "{error}"
    );
    assert_eq!(statuses().await, ["failed"]);
}

#[laravel::test(app = unconfirmed)]
async fn the_fake_provider_can_lose_its_answer(_app: Application) {
    let error = to("09121234567").send("سلام").await.unwrap_err();

    assert!(
        matches!(error, Error::Unconfirmed { .. }) && error.is_permanent(),
        "{error}"
    );
    assert_eq!(statuses().await, ["unconfirmed"]);
}

#[laravel::test(app = custom)]
async fn a_provider_of_your_own(_app: Application) {
    assert_eq!(to("09121234567").send("hi").await.unwrap().id, "g-09121234567");
    assert!(matches!(
        to("09121234567").send("refused").await,
        Err(Error::Failed { recipient: true, .. })
    ));
    assert!(statuses().await.is_empty());
}

#[laravel::test(app = custom_that_stores)]
async fn storing_can_be_turned_on(_app: Application) {
    to("09121234567").send("hi").await.unwrap();

    assert_eq!(statuses().await, ["sent"]);
}

#[laravel::test(app = without_a_table)]
async fn a_missing_table_does_not_fail_a_message(_app: Application) {
    to("09121234567").send("سلام").await.unwrap();
}

#[tokio::test]
async fn events_and_a_wrong_listener() {
    for result in ["sent", "failed"] {
        let seen = Arc::new(Mutex::new(Vec::new()));
        let (sent, failed) = (Arc::clone(&seen), Arc::clone(&seen));
        let app = configure(&[("PAYAMAK_FAKE_RESULT", result)])
            .with_events(move |events, _| {
                let (sent, failed) = (Arc::clone(&sent), Arc::clone(&failed));
                events.listen(move |event: Event<MessageSent>| {
                    sent.lock()
                        .unwrap()
                        .push(format!("sent {} {}", event.message.text, event.receipt.provider));
                    async { Err::<(), _>(laravel::Error::msg("a listener's mistake doesn't fail the message")) }
                });
                events.listen(move |event: Event<MessageFailed>| {
                    failed.lock().unwrap().push(format!("failed {}", event.to));
                    async {}
                });
            })
            .create();
        let answer = app.scope(async || to("09121234567").send("hi").await).await;

        assert_eq!(answer.is_ok(), result == "sent");
        let expected = if result == "sent" {
            "sent hi fake"
        } else {
            "failed 09121234567"
        };
        assert_eq!(*seen.lock().unwrap(), [expected]);
    }
}

#[laravel::test(app = with_failover)]
async fn the_test_fake_goes_through_failover(_app: Application) {
    let sms = fake().await;
    sms.assert_nothing_sent();
    let send = async || to("09121234567").send("سلام").await;

    assert_eq!(send().await.unwrap().provider, "kavenegar");
    sms.fail_at("kavenegar");
    assert_eq!(send().await.unwrap().provider, "smsir");

    sms.work().lose_answer_at("kavenegar");
    assert!(matches!(send().await, Err(Error::Unconfirmed { .. })));
    assert_eq!(
        to("09121234567")
            .allow_duplicates(true)
            .send("سلام")
            .await
            .unwrap()
            .provider,
        "smsir"
    );
    sms.work().refuse();
    let Err(Error::Failed {
        attempts,
        recipient: true,
    }) = send().await
    else {
        panic!("a refused number should stop failover");
    };
    assert_eq!(attempts.len(), 1);
    sms.work().fail();
    let Err(Error::Failed {
        attempts,
        recipient: false,
    }) = send().await
    else {
        panic!("both providers should fail");
    };
    assert_eq!(attempts.len(), 2);

    sms.assert_sent_count(3)
        .assert_sent(|sent| sent.to == "09121234567" && sent.message.text == "سلام");
}

#[laravel::test(app = with_failover)]
async fn a_message_can_choose_its_providers(_app: Application) {
    let sms = fake().await;
    sms.fail_at("kavenegar");

    assert!(to("09121234567").without_failover().send("a").await.is_err());
    assert_eq!(
        to("09121234567").via("smsir").send("b").await.unwrap().provider,
        "smsir"
    );
    let error = to("09121234567").via("niksms").send("c").await.unwrap_err();
    assert!(error.to_string().contains("NIKSMS_PASSWORD"), "{error}");
    sms.assert_sent_count(1);
}

#[derive(Clone, Serialize, Deserialize)]
struct User {
    mobile: Option<String>,
}

impl Receives<Payamak> for User {
    fn route(&self) -> Option<String> {
        self.mobile.clone()
    }
}

#[derive(Clone, Serialize, Deserialize)]
struct OrderSent {
    text: String,
}

#[laravel::notification]
impl OrderSent {
    #[via(Payamak)]
    fn payamak(&self, _user: &User) -> Message {
        Message::text(&self.text).via("smsir")
    }
}

#[laravel::test(app = with_failover)]
async fn notifications(_app: Application) -> laravel::Result<()> {
    let sms = fake().await;
    let user = User {
        mobile: Some("09121234567".into()),
    };
    let nobody = User { mobile: None };

    notification::to(&user)
        .send(OrderSent {
            text: "ارسال شد".into(),
        })
        .await?;
    notification::to(&nobody).send(OrderSent { text: "هیچ".into() }).await?;
    notification::to(&user)
        .queue(OrderSent {
            text: "در راه".into()
        })
        .await?;
    assert!(
        notification::to(&user)
            .send(OrderSent { text: " ".into() })
            .await
            .is_err()
    );

    sms.assert_sent_count(2)
        .assert_sent(|sent| sent.provider == "smsir" && sent.message.text == "ارسال شد")
        .assert_sent(|sent| sent.message.text == "در راه");

    Ok(())
}

#[laravel::test(app = with_failover)]
async fn wrong_messages_never_reach_a_provider(_app: Application) {
    let sms = fake().await;
    let template =
        async |name: &str, vars: &[(&str, &str)]| to("09121234567").template(name, vars.iter().copied()).await;

    for (result, expected) in [
        (to("02188776655").send("سلام").await, "isn't an Iranian mobile number"),
        (to("09121234567").send("  ").await, "has no text"),
        (
            template("order", &[("name", "a"), ("number", "b")]).await,
            "list them in order",
        ),
        (template("order", &[("number", "b")]).await, "needs the variable `name`"),
        (template("nik", &[("code", "1")]).await, "has no version for"),
        (template("text", &[("name", "a")]).await, "needs the variable `code`"),
    ] {
        let error = result.unwrap_err();
        assert!(
            matches!(&error, Error::Invalid(reason) if reason.contains(expected)),
            "{error}"
        );
    }
    sms.assert_nothing_sent();

    template("text", &[("name", "{code}"), ("code", "1")]).await.unwrap();
    sms.assert_sent_count(1);
}

#[tokio::test]
async fn wrong_settings_stop_the_application() {
    let cases: [(&str, &[(&str, &str)]); 11] = [
        (
            "no text message provider `kavengar`",
            &[("PAYAMAK_PROVIDER", "kavengar")],
        ),
        ("needs KAVENEGAR_API_KEY", &[("PAYAMAK_PROVIDER", "kavenegar")]),
        (
            "needs MELIPAYAMAK_USERNAME",
            &[("PAYAMAK_PROVIDER", "melipayamak"), ("MELIPAYAMAK_API_KEY", "a")],
        ),
        (
            "SMSIR_SENDER is",
            &[
                ("PAYAMAK_PROVIDER", "smsir"),
                ("SMSIR_API_KEY", "a"),
                ("SMSIR_SENDER", "+98"),
            ],
        ),
        ("needs FARAZSMS_API_KEY", &[("PAYAMAK_FAILOVER", "farazsms")]),
        ("failover can't use fake", &[("PAYAMAK_FAILOVER", "fake")]),
        ("PAYAMAK_TIMEOUT must be", &[("PAYAMAK_TIMEOUT", "0")]),
        ("PAYAMAK_FAKE_RESULT is `no`", &[("PAYAMAK_FAKE_RESULT", "no")]),
        (
            "SMSIR_LOW_CREDIT must be above 0",
            &[("SMSIR_API_KEY", "a"), ("SMSIR_LOW_CREDIT", "0")],
        ),
        ("needs SMSIR_API_KEY", &[("SMSIR_LOW_CREDIT", "5")]),
        ("PAYAMAK_LOW_CREDIT_NUMBERS", &[("PAYAMAK_LOW_CREDIT_NUMBERS", "123")]),
    ];
    for (expected, envs) in cases {
        let error = configure(envs).create().boot().await.unwrap_err();
        assert!(error.to_string().contains(expected), "{error}");
    }

    for (expected, provider, template) in [
        ("isn't a provider", "kavengar", Template::id("a")),
        ("must be a number", "smsir", Template::id("login")),
        ("has no templates", "niksms", Template::id("login")),
        ("sends only templates", "msgway", Template::text("{code}")),
        ("either an id or a text", "kavenegar", Template::id("")),
    ] {
        let app = configure(&[]).with_config(move |config, _| {
            config.section_mut::<PayamakConfig>().templates =
                [("login".to_owned(), [(provider.to_owned(), template.clone())].into())].into();
        });
        let error = app.create().boot().await.unwrap_err();
        assert!(error.to_string().contains(expected), "{error}");
    }
}

fn with_calls() -> Application {
    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([("DATABASE_URL", "sqlite::memory:")])
        .with_envs(FAILOVER)
        .with_envs([("FARAZSMS_API_KEY", "c")])
        .with_providers(|providers| {
            providers.add(
                PayamakServiceProvider::new()
                    .with_provider("texts", MyPanel)
                    .with_provider("calls", MyCalls)
                    .with_templates(MyTemplates),
            );
        })
        .with_config(|config, _| {
            config.section_mut::<PayamakConfig>().templates = ["login", "order"]
                .map(|name| {
                    let template = Template::text("settings {code}");

                    (name.to_owned(), [("kavenegar".to_owned(), template)].into())
                })
                .into();
        })
        .create()
}

#[laravel::test(app = with_calls)]
async fn calls(_app: Application) -> laravel::Result<()> {
    let receipt = to("09121234567").via("texts").failover(["calls"]).call("hi").await?;
    assert_eq!((receipt.provider.as_str(), receipt.id.as_str()), ("calls", "call hi"));

    let sms = fake().await;
    let error = to("09121234567")
        .via("smsir")
        .failover(["farazsms", "texts"])
        .call("سلام")
        .await
        .unwrap_err();
    assert_eq!(
        error,
        Error::Invalid(
            "no provider can make this call: smsir has no voice calls; farazsms reads only a code in a call, so the text must have only digits; texts has no voice calls"
                .into()
        )
    );
    to("09121234567")
        .call_template("its-own-name", [("code", 1234)])
        .await?;
    sms.assert_sent_count(1)
        .assert_sent(|sent| sent.provider == "kavenegar" && sent.message.voice);

    Ok(())
}

#[laravel::test(app = with_calls)]
async fn the_application_can_find_templates(_app: Application) {
    let sms = fake().await;
    let send = async |name: &str| to("09121234567").template(name, [("code", 1)]).await;

    for (name, provider) in [
        ("login", "smsir"),
        ("order", "kavenegar"),
        ("its-own-name", "kavenegar"),
    ] {
        assert_eq!(send(name).await.unwrap().provider, provider);
    }
    assert!(matches!(send("wrong").await, Err(Error::Invalid(reason)) if reason.contains("must be a number")));
    let error = send("broken").await.unwrap_err();
    assert!(
        matches!(&error, Error::Template(reason) if reason.contains("the database is down")) && !error.is_permanent(),
        "{error}"
    );
    sms.assert_sent_count(3);
}

fn with_accounts() -> Application {
    configure(&[
        ("MEDIANA_API_KEY", "a"),
        ("SMSIR_API_KEY", "b"),
        ("MAGFA_USERNAME", "c"),
        ("MAGFA_PASSWORD", "d"),
        ("KAVENEGAR_API_KEY", "e"),
        ("ASANAK_USERNAME", "f"),
        ("ASANAK_PASSWORD", "g"),
    ])
    .create()
}

#[laravel::test(app = with_accounts)]
async fn a_text_can_wait(_app: Application) -> laravel::Result<()> {
    let sms = fake().await;
    let at = laravel::now().plus(1.hour());

    to("09121234567")
        .via("mediana")
        .failover(["smsir"])
        .at(at.clone())
        .send("سلام")
        .await?;
    sms.assert_sent(|sent| sent.provider == "smsir" && sent.at == Some(at.timestamp()));

    let pending = |provider: &str| to("09121234567").via(provider).without_failover();
    let past = laravel::now().minus(1.minute());
    let no_vars = [("", ""); 0];
    for (result, reason) in [
        (
            pending("magfa").at(at.clone()).send("سلام").await,
            "no provider can send this message later: magfa can't send at a later time",
        ),
        (
            pending("smsir").at(at.clone()).template("123", no_vars).await,
            "no provider can send this message later: smsir can't send a template at a later time, so give the template a text for it",
        ),
        (
            pending("smsir").at(past).send("سلام").await,
            "the time of the message is in the past",
        ),
        (
            pending("smsir").at(at).call("1234").await,
            "a call can't wait for a time",
        ),
    ] {
        assert_eq!(result, Err(Error::Invalid(reason.into())));
    }
    sms.assert_sent_count(1);

    Ok(())
}

#[laravel::test(app = with_accounts)]
async fn questions(_app: Application) -> laravel::Result<()> {
    let receipt = |provider: &str| Receipt {
        provider: provider.into(),
        id: "1".into(),
    };

    // The fake provider answers without a test's fake.
    assert_eq!(status(&receipt("fake")).await?, DeliveryStatus::Delivered);
    assert!(received("fake").await?.is_empty());
    assert_eq!(
        status(&receipt("asanak")).await,
        Err(Error::Invalid(
            "this package can't ask asanak for delivery reports".into()
        ))
    );
    assert!(matches!(credit("nobody").await, Err(Error::Invalid(_))));

    let sms = fake().await;
    let balance = Balance {
        amount: 5000,
        unit: "rial",
    };
    sms.report(DeliveryStatus::Blocked)
        .credit(balance.clone())
        .receive([ReceivedMessage {
            from: "09351234567".into(),
            text: "لغو".into(),
            ..ReceivedMessage::default()
        }]);
    assert_eq!(status(&receipt("kavenegar")).await?, DeliveryStatus::Blocked);
    assert_eq!(credit("kavenegar").await?, balance);
    assert_eq!(received("kavenegar").await?.len(), 1);
    assert!(received("kavenegar").await?.is_empty());
    sms.fail_at("kavenegar");
    assert!(matches!(
        status(&receipt("kavenegar")).await,
        Err(Error::Request { provider, .. }) if provider == "kavenegar"
    ));

    Ok(())
}

#[laravel::test(app = with_inbox)]
async fn many_numbers_are_stored(_app: Application) -> laravel::Result<()> {
    let mut numbers: Vec<String> = (0..250).map(|i| format!("0912{i:07}")).collect();
    // A row that the database refuses doesn't lose the others.
    db::default_connection()?
        .query(
        r#"create trigger refuse before insert on payamak_messages when new."to" = '09120000120' begin select raise(abort, 'no'); end"#,
    )
    .unprepared()
    .await?;
    let results = to_many(numbers.clone()).send_each("سلام").await?;
    assert!(results.len() == 250 && results.iter().all(|sent| sent.result.is_ok()));

    numbers.remove(120);
    let stored: Vec<String> = db::table("payamak_messages").order_by("id").pluck("to").await?;
    assert_eq!(stored, numbers);

    Ok(())
}

/// Keeps how many messages were stored when each number got the text.
struct CountsRows(Arc<Mutex<Vec<u64>>>);

impl Provider for CountsRows {
    async fn send(&self, delivery: &Delivery) -> Result<String, ProviderError> {
        let count = db::table("payamak_messages").count().await.unwrap();
        self.0.lock().unwrap().push(count);

        Ok(delivery.to.clone())
    }
}

fn many_numbers() -> Vec<String> {
    (0..250).map(|i| format!("0912{i:07}")).collect()
}

#[tokio::test]
async fn a_long_list_is_stored_while_it_goes_out() {
    let stored = Arc::new(Mutex::new(Vec::new()));
    let counts = CountsRows(Arc::clone(&stored));
    let app = Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([
            ("DATABASE_URL", "sqlite::memory:"),
            ("PAYAMAK_PROVIDER", "panel"),
            ("PAYAMAK_STORE", "true"),
        ])
        .with_providers(|providers| {
            providers.add(PayamakServiceProvider::new().with_provider("panel", counts));
        })
        .with_migrations(migrations())
        .refresh_database()
        .create();
    app.scope(async || {
        to_many(many_numbers()).send_each("سلام").await.unwrap();
        assert_eq!(db::table("payamak_messages").count().await.unwrap(), 250);
    })
    .await;
    let stored = stored.lock().unwrap();
    assert_eq!([stored[99], stored[100], stored[199], stored[249]], [0, 100, 100, 200]);
}

#[tokio::test]
async fn a_missing_table_has_two_reports() {
    let reports = Arc::new(Mutex::new(Vec::new()));
    let seen = Arc::clone(&reports);
    let app = configure(&[("PAYAMAK_STORE", "true")])
        .with_errors(move |errors, _| {
            let seen = Arc::clone(&seen);
            errors.report_all(move |error| seen.lock().unwrap().push(error.to_string()));
        })
        .create();
    app.scope(async || {
        let results = to_many(many_numbers()).send_each("سلام").await.unwrap();
        assert!(results.iter().all(|sent| sent.result.is_ok()));
    })
    .await;
    let reports = reports.lock().unwrap();
    assert_eq!(reports.len(), 2, "{reports:?}");
    assert!(reports[0].starts_with("a text message couldn't"), "{reports:?}");
    assert!(reports[1].starts_with("249 more text messages couldn't"), "{reports:?}");
}

/// Rejects the first two texts.
struct FailsTwice(Arc<Mutex<usize>>);

impl Provider for FailsTwice {
    async fn send(&self, _: &Delivery) -> Result<String, ProviderError> {
        let mut tries = self.0.lock().unwrap();
        *tries += 1;
        if *tries <= 2 {
            return Err(ProviderError::Rejected(
                Failure::RateLimited,
                "too many requests".into(),
            ));
        }

        Ok("1".into())
    }
}

#[tokio::test]
async fn a_low_credit_text_that_failed_is_tried_again() {
    // The answer to the credit's request is the same for every check.
    let server = std::net::TcpListener::bind("127.0.0.1:0").unwrap();
    let url = format!("http://{}", server.local_addr().unwrap());
    std::thread::spawn(move || {
        use std::io::{Read, Write};
        for stream in server.incoming() {
            let mut stream = stream.unwrap();
            let _ = stream.read(&mut [0; 4096]);
            let body = r#"{"status":1,"message":"ok","data":100}"#;
            let _ = write!(
                stream,
                "HTTP/1.1 200 OK\r\ncontent-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{body}",
                body.len()
            );
        }
    });

    let tries = Arc::new(Mutex::new(0));
    let events = Arc::new(Mutex::new(0));
    let (panel, seen) = (FailsTwice(Arc::clone(&tries)), Arc::clone(&events));
    let app = Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([
            ("PAYAMAK_PROVIDER", "panel"),
            ("SMSIR_API_KEY", "a"),
            ("SMSIR_LOW_CREDIT", "500"),
            ("PAYAMAK_LOW_CREDIT_NUMBERS", "09121234567"),
        ])
        .with_providers(|providers| {
            providers.add(PayamakServiceProvider::new().with_provider("panel", panel));
        })
        .with_config(move |config, _| {
            config
                .section_mut::<PayamakConfig>()
                .accounts
                .get_mut("smsir")
                .unwrap()
                .url = url;
        })
        .with_events(move |registrar, _| {
            let seen = Arc::clone(&seen);
            registrar.listen(move |_: Event<CreditLow>| {
                *seen.lock().unwrap() += 1;
                async {}
            });
        })
        .create();
    for _ in 0..5 {
        app.command("payamak:credit --alert").await.assert_successful();
    }
    assert_eq!((*tries.lock().unwrap(), *events.lock().unwrap()), (3, 1));
}

#[laravel::test(app = with_accounts)]
async fn a_text_goes_to_many_numbers(_app: Application) -> laravel::Result<()> {
    let sms = fake().await;
    let numbers = ["09121234567", "09351234567"];

    let results = to_many(["۰۹۱۲۱۲۳۴۵۶۷", "0935 123 4567", "+989121234567"])
        .via("kavenegar")
        .send_each("سلام")
        .await?;
    assert!(results.iter().map(|sent| sent.to.as_str()).eq(numbers));
    sms.assert_sent_count(2);

    sms.fail_at("kavenegar");
    let to_both = || to_many(numbers).via("kavenegar");
    let results = to_both().failover(["smsir"]).send_each("سلام").await?;
    assert_eq!(results[0].result.as_ref().unwrap().provider, "smsir");
    let results = to_both().without_failover().send_each("سلام").await?;
    assert!(matches!(results[1].result, Err(Error::Failed { .. })));

    for (result, reason) in [
        (
            to_many(["09121234567", "123"]).send_each("سلام").await,
            "number 2 of the list isn't an Iranian mobile number",
        ),
        (
            to_many([""; 0]).send_each("سلام").await,
            "the text has no numbers to go to",
        ),
        (
            to_both().message_each(Message::call("1234")).await,
            "only a text can go to many numbers",
        ),
    ] {
        assert_eq!(result, Err(Error::Invalid(reason.into())));
    }
    assert!(matches!(to_both().send("سلام").await, Err(Error::Invalid(_))));
    sms.assert_sent_count(4);

    Ok(())
}

#[tokio::test]
async fn low_credit_alerts_once() {
    let low = Arc::new(Mutex::new(Vec::new()));
    let seen = Arc::clone(&low);
    let app = configure(&[
        ("PAYAMAK_PROVIDER", "smsir"),
        ("PAYAMAK_FAILOVER", "amoot"),
        ("SMSIR_API_KEY", "a"),
        ("AMOOT_API_KEY", "b"),
        ("KAVENEGAR_API_KEY", "c"),
        ("SMSIR_LOW_CREDIT", "500"),
        ("PAYAMAK_LOW_CREDIT_NUMBERS", "09121234567,09351234567"),
    ])
    .with_events(move |events, _| {
        let seen = Arc::clone(&seen);
        events.listen(move |event: Event<CreditLow>| {
            seen.lock().unwrap().push(event.provider.clone());
            async {}
        });
    })
    .create();
    let left = |amount| Balance { amount, unit: "rial" };
    let sms = app.scope(async || fake().await).await;

    sms.credit(left(501));
    let credits = app.scope(async || credits().await.unwrap()).await;
    let names: Vec<&str> = credits.iter().map(|credit| credit.provider.as_str()).collect();
    assert_eq!(names, ["smsir", "amoot", "kavenegar"]);
    assert_eq!(credits[0].limit, Some(500));
    assert!(!credits[0].is_low());

    for (amount, alerts) in [(501, 0), (500, 1), (300, 1), (900, 1), (100, 2)] {
        sms.credit(left(amount));
        app.command("payamak:credit --alert").await.assert_successful();
        assert_eq!(low.lock().unwrap().len(), alerts, "at {amount}");
        sms.assert_sent_count(alerts * 2);
    }
    sms.assert_sent(|sent| {
        sent.to == "09351234567" && sent.message.text == "اعتبار پنل پیامک smsir کم شده است: 100 ریال"
    });
    app.command("payamak:credit")
        .await
        .assert_successful()
        .assert_output_contains("Low");
    app.command("schedule:list")
        .await
        .assert_output_contains("payamak:credit --alert");

    sms.fail_at("smsir");
    app.command("payamak:credit --alert").await.assert_successful();
    assert_eq!(low.lock().unwrap().len(), 2);
}

#[tokio::test]
async fn failures_have_a_code() {
    let seen = Arc::new(Mutex::new(Vec::new()));
    let sent = Arc::clone(&seen);
    let app = Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs(FAILOVER)
        .with_providers(|providers| {
            let provider = PayamakServiceProvider::new();
            providers.add(
                provider
                    .with_provider("mypanel", MyPanel)
                    .with_provider("calls", MyCalls),
            );
        })
        .with_events(move |events, _| {
            let sent = Arc::clone(&sent);
            events.listen(move |event: Event<MessageSent>| {
                sent.lock().unwrap().extend(event.attempts.clone());
                async {}
            });
        })
        .create();

    app.scope(async || {
        let pending = to("09121234567").via("mypanel").failover(["calls"]);
        assert_eq!(pending.send("no money").await.unwrap().provider, "calls");
        let attempt = Attempt {
            provider: "mypanel".into(),
            reason: "no money".into(),
            failure: Failure::NoCredit,
        };
        assert_eq!(*seen.lock().unwrap(), [attempt]);

        let sms = fake().await;
        sms.fail_at_with("kavenegar", Failure::TemplateMissing)
            .refuse_at("smsir");
        let Err(Error::Failed { attempts, .. }) = to("09121234567").send("سلام").await else {
            panic!("both providers should fail");
        };
        let failures: Vec<&str> = attempts.iter().map(|attempt| attempt.failure.as_str()).collect();
        assert_eq!(failures, ["template_missing", "refused"]);
        assert!(matches!(
            credit("kavenegar").await,
            Err(Error::Request {
                failure: Failure::TemplateMissing,
                ..
            })
        ));
        sms.assert_nothing_sent();
    })
    .await;
}

#[derive(Clone, Default)]
struct MyAccounts(Arc<Mutex<Vec<Account>>>);

impl FindAccounts for MyAccounts {
    async fn find(&self) -> laravel::Result<Vec<Account>> {
        let accounts = self.0.lock().unwrap().clone();
        if accounts.iter().any(|account| account.provider == "broken") {
            return Err(laravel::Error::msg("the database is down"));
        }

        Ok(accounts)
    }
}

#[tokio::test]
async fn the_application_can_keep_the_accounts() {
    let accounts = MyAccounts::default();
    let found = accounts.clone();
    let app = Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs([("PAYAMAK_PROVIDER", "mediana"), ("MEDIANA_API_KEY", "env")])
        .with_providers(move |providers| {
            providers.add(PayamakServiceProvider::new().with_accounts(accounts.clone()));
        })
        .create();
    let account = |provider: &str, key: &str| Account {
        provider: provider.into(),
        key: key.into(),
        ..Account::default()
    };
    let set = |accounts: &[Account]| *found.0.lock().unwrap() = accounts.to_vec();
    let sms = app.scope(async || fake().await).await;
    let send = async || app.scope(async || to("09121234567").send("سلام").await).await;
    let provider = async || send().await.unwrap().provider;
    let names = async || {
        let credits = app.scope(async || credits().await.unwrap()).await;

        credits.into_iter().map(|credit| credit.provider).collect::<Vec<_>>()
    };

    // Without any, the settings are used.
    assert_eq!(provider().await, "mediana");

    // Each change works in the next operation, in the same process.
    let mut rows = [account("smsir", "a"), account("kavenegar", "b")];
    rows[0].low_credit = Some(0);
    rows[1].low_credit = Some(500);
    set(&rows);
    assert_eq!(provider().await, "smsir");
    sms.fail_at("smsir");
    assert_eq!(provider().await, "kavenegar");
    assert_eq!(names().await, ["smsir", "kavenegar"]);
    sms.work();

    rows[0].disabled = true;
    set(&rows);
    assert_eq!(provider().await, "kavenegar");
    let via = app
        .scope(async || to("09121234567").via("smsir").send("سلام").await)
        .await;
    assert_eq!(via.unwrap().provider, "kavenegar");
    assert_eq!(names().await, ["kavenegar"]);
    let receipt = Receipt {
        provider: "smsir".into(),
        id: "1".into(),
    };
    let asked = app.scope(async || status(&receipt).await).await;
    assert_eq!(asked, Ok(DeliveryStatus::Delivered));
    app.command("schedule:list")
        .await
        .assert_output_contains("payamak:credit --alert");
    app.command("payamak:credit --alert")
        .await
        .assert_successful()
        .assert_output_contains("kavenegar");

    rows[1].disabled = true;
    for (accounts, reason) in [
        (&rows[..], "every account that could send this message is disabled"),
        (
            &[account("smsir", "")],
            "the application's account for smsir needs a key",
        ),
        (
            &[account("smsir", "a"), account("smsir", "b")],
            "the application gave more than one account for smsir",
        ),
        (&[account("", "a")], "one of the application's accounts has no provider"),
    ] {
        set(accounts);
        assert_eq!(send().await, Err(Error::Invalid(reason.into())));
    }
    set(&[account("broken", "a")]);
    let error = send().await.unwrap_err();
    assert!(
        matches!(&error, Error::Accounts(reason) if reason.contains("the database is down")) && !error.is_permanent(),
        "{error}"
    );
}
