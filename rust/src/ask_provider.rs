use std::sync::Arc;

use laravel::time::{Timestamp, civil, tz};
use serde_json::Value;

use crate::api::{Answer, Api, scalar};
use crate::fake::Recording;
use crate::message::normalize;
use crate::payamak::Service;
use crate::providers::{Ask, FAKE, Included, included};
use crate::{Error, PayamakConfig, ProviderError, Receipt};

/// What became of a message after a provider accepted it. The providers have more kinds than these.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum DeliveryStatus {
    /// The provider still has the message, or it waits for its time.
    Pending,
    /// The operator has the message.
    Sent,
    /// The phone got the message.
    Delivered,
    /// The operator had the message and the phone didn't get it.
    Undelivered,
    /// The number's owner blocked messages like this one.
    Blocked,
    /// The message never went out, or was canceled.
    Failed,
    /// The provider doesn't know, such as for an old message.
    Unknown,
}

/// What is left in an account.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Balance {
    /// The amount, in the unit.
    pub amount: f64,
    /// This is `rial`, `toman`, or `messages`. It is empty when the provider's documentation doesn't say.
    pub unit: &'static str,
}

/// A message that someone sent to your line.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ReceivedMessage {
    /// The provider's number for the message. It is empty when the provider gives none.
    pub id: String,
    /// The number, such as 09121234567. A number that isn't a mobile's stays as the provider writes it.
    pub from: String,
    /// Your line.
    pub to: String,
    /// The message's text.
    pub text: String,
    /// When the provider got it. There is none when the provider's time can't be read.
    pub at: Option<Timestamp>,
}

/// Asks a message's provider what became of it.
///
/// ```no_run
/// # async fn example() -> laravel::Result<()> {
/// let receipt = laravel_payamak::to("09121234567").send("سلام").await?;
/// let status = laravel_payamak::status(&receipt).await?;
/// # Ok(())
/// # }
/// ```
///
/// # Errors
///
/// Returns [`Error::Invalid`] when the provider has no reports, and [`Error::Request`] when it doesn't answer.
///
/// # Panics
///
/// Panics outside an application with [`PayamakServiceProvider`](crate::PayamakServiceProvider).
pub async fn status(receipt: &Receipt) -> Result<DeliveryStatus, Error> {
    let name = &receipt.provider;
    match find(name, "delivery reports", |provider| provider.status).await? {
        Found::Provider(api, ask) => ask(&api, &receipt.id).await.map_err(|error| failed(name, &error)),
        Found::Fake(fake) => fake.map_or(Ok(DeliveryStatus::Delivered), |fake| fake.status(name)),
    }
}

/// Asks a provider what is left in your account.
///
/// # Errors
///
/// Returns [`Error::Invalid`] when the provider can't tell, and [`Error::Request`] when it doesn't answer.
///
/// # Panics
///
/// Panics outside an application with [`PayamakServiceProvider`](crate::PayamakServiceProvider).
pub async fn credit(provider: &str) -> Result<Balance, Error> {
    match find(provider, "credit", |provider| provider.credit).await? {
        Found::Provider(api, ask) => ask(&api, "").await.map_err(|error| failed(provider, &error)),
        Found::Fake(fake) => fake.map_or(Ok(Balance::default()), |fake| fake.credit(provider)),
    }
}

/// Asks a provider for the messages that people sent to your line. Some providers give each message only once, so store
/// what you get. The guide says which.
///
/// # Errors
///
/// Returns [`Error::Invalid`] when the provider can't tell, and [`Error::Request`] when it doesn't answer.
///
/// # Panics
///
/// Panics outside an application with [`PayamakServiceProvider`](crate::PayamakServiceProvider).
pub async fn received(provider: &str) -> Result<Vec<ReceivedMessage>, Error> {
    match find(provider, "received messages", |provider| provider.received).await? {
        Found::Provider(api, ask) => ask(&api, "").await.map_err(|error| failed(provider, &error)),
        Found::Fake(fake) => fake.map_or(Ok(Vec::new()), |fake| fake.received(provider)),
    }
}

/// Who answers a question.
enum Found<T> {
    Provider(Api, Ask<T>),
    /// The test's fake, or the fake provider without one.
    Fake(Option<Arc<Recording>>),
}

/// Finds the provider and how it answers a question. `subject` names the question.
async fn find<T>(name: &str, subject: &str, question: impl Fn(&Included) -> Option<Ask<T>>) -> Result<Found<T>, Error> {
    let service = laravel::resolve::<Service>()
        .await
        .expect("the application should have PayamakServiceProvider among its providers");
    let config = laravel::config().section::<PayamakConfig>().clone();
    config.check_provider(&service, name)?;
    let fake = service.fake();
    if name == FAKE || fake.is_some() {
        return Ok(Found::Fake(fake));
    }

    let provider = included(name);
    match provider.and_then(|provider| Some((provider, question(provider)?))) {
        Some((provider, ask)) => Ok(Found::Provider(config.api(provider, false), ask)),
        None => Err(Error::Invalid(format!("this package can't ask {name} for {subject}"))),
    }
}

fn failed(provider: &str, error: &ProviderError) -> Error {
    Error::Request {
        provider: provider.into(),
        reason: error.reason().into(),
    }
}

/// Reads an amount. Without one, the answer can't be read.
pub(crate) fn balance(answer: &Answer, amount: &Value, unit: &'static str) -> Result<Balance, ProviderError> {
    match scalar(amount).parse() {
        Ok(amount) => Ok(Balance { amount, unit }),
        Err(_) => Err(answer.unreadable()),
    }
}

/// What a provider calls the values of a received message, in lowercase.
pub(crate) struct Names {
    /// It is empty when the provider has none.
    pub id: &'static str,
    pub from: &'static str,
    pub to: &'static str,
    pub text: &'static str,
    pub at: &'static str,
}

/// Makes messages of what a provider says. Some providers give a message only once, so nothing here fails.
pub(crate) fn messages(items: &Value, names: &Names) -> Vec<ReceivedMessage> {
    let items = items.as_array().into_iter().flatten();

    items
        .map(|item| {
            let from = scalar(&item[names.from]);

            ReceivedMessage {
                id: scalar(&item[names.id]),
                from: normalize(&from).unwrap_or(from),
                to: scalar(&item[names.to]),
                text: scalar(&item[names.text]),
                at: moment(&scalar(&item[names.at])),
            }
        })
        .collect()
}

/// Tehran has had no daylight saving time since 2022.
pub(crate) fn tehran() -> tz::TimeZone {
    tz::TimeZone::fixed(tz::Offset::from_seconds(12_600).expect("three and a half hours is an offset"))
}

/// Reads a Unix time or a date. A date without a zone is in Tehran's time.
fn moment(text: &str) -> Option<Timestamp> {
    if let Ok(second) = text.parse() {
        return Timestamp::from_second(second).ok();
    }
    if let Ok(at) = text.parse() {
        return Some(at);
    }
    let local: civil::DateTime = text.parse().ok()?;

    local.to_zoned_datetime(tehran()).ok().map(|at| at.timestamp())
}
