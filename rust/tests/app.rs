use std::sync::{Arc, Mutex};

use laravel::db;
use laravel::event::Event;
use laravel::foundation::ApplicationBuilder;
use laravel::notification::{self, Receives};
use laravel::testing::prelude::*;
use laravel_payamak::{
    Delivery, Error, Message, MessageFailed, MessageSent, Payamak, PayamakConfig, PayamakServiceProvider, Provider,
    ProviderError, Template, fake, to,
};
use serde::{Deserialize, Serialize};

struct MyPanel;

impl Provider for MyPanel {
    async fn send(&self, delivery: &Delivery) -> Result<String, ProviderError> {
        match delivery.text.as_str() {
            "refused" => Err(ProviderError::Refused("blocked".into())),
            _ => Ok(format!("g-{}", delivery.to)),
        }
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

fn with_inbox() -> Application {
    configure(&[("PAYAMAK_INBOX", "true")]).refresh_database().create()
}

fn without_inbox() -> Application {
    configure(&[]).refresh_database().create()
}

fn failing() -> Application {
    configure(&[("PAYAMAK_FAKE_RESULT", "failed")])
        .refresh_database()
        .create()
}

fn unconfirmed() -> Application {
    configure(&[("PAYAMAK_FAKE_RESULT", "unconfirmed")])
        .refresh_database()
        .create()
}

fn custom() -> Application {
    configure(&[("PAYAMAK_PROVIDER", "mypanel")])
        .refresh_database()
        .create()
}

fn custom_that_stores() -> Application {
    configure(&[("PAYAMAK_PROVIDER", "mypanel"), ("PAYAMAK_STORE", "true")])
        .refresh_database()
        .create()
}

fn without_a_table() -> Application {
    configure(&[]).create()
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
async fn the_fake_provider_fills_the_inbox(app: Application) -> laravel::Result<()> {
    app.get("/payamak").await.assert_ok().assert_see("No messages yet");

    let receipt = to("۰۹۱۲ ۱۲۳ ۴۵۶۷").send("سلام <b>علی</b>").await?;
    assert_eq!(receipt.provider, "fake");
    assert!(!receipt.id.is_empty());
    to("09351234567").template("login", [("code", 4821)]).await?;

    let page = app.get("/payamak").await;
    page.assert_ok()
        .assert_see("09121234567")
        .assert_see("سلام &lt;b&gt;علی&lt;/b&gt;")
        .assert_see("login")
        .assert_see("4821")
        .assert_header("cache-control", "no-store");

    Ok(())
}

#[laravel::test(app = without_inbox)]
async fn the_inbox_is_off_outside_the_local_environment(app: Application) {
    app.get("/payamak").await.assert_not_found();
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
            .refresh_database()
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
    let cases: [(&str, &[(&str, &str)]); 8] = [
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
