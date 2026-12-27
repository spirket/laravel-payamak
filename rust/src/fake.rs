use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use laravel::time::Timestamp;

use crate::payamak::{Service, service};
use crate::{Balance, Delivery, DeliveryStatus, Error, Failure, Message, ProviderError, ReceivedMessage};

/// A message that a provider of [`fake`] accepted.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Sent {
    /// The provider that accepted it.
    pub provider: String,
    /// The number, such as 09121234567.
    pub to: String,
    /// What the application sent.
    pub message: Message,
    /// When the provider should send it. There is none for now.
    pub at: Option<Timestamp>,
}

#[derive(Default)]
struct State {
    sent: Vec<Sent>,
    answers: BTreeMap<String, ProviderError>,
    status: Option<DeliveryStatus>,
    balance: Balance,
    received: Vec<ReceivedMessage>,
}

/// What a fake keeps while it is in use.
#[derive(Default)]
pub(crate) struct Recording(Mutex<State>);

/// The key for every provider.
const ALL: &str = "*";

impl Recording {
    fn state(&self) -> MutexGuard<'_, State> {
        self.0.lock().unwrap_or_else(PoisonError::into_inner)
    }

    pub fn answer(&self, provider: &str, delivery: &Delivery, message: &Message) -> Result<String, ProviderError> {
        let mut state = self.state();
        if let Some(error) = state.answers.get(provider).or_else(|| state.answers.get(ALL)) {
            return Err(error.clone());
        }
        state.sent.push(Sent {
            provider: provider.into(),
            to: delivery.to.clone(),
            message: message.clone(),
            at: delivery.at,
        });

        Ok(delivery.id.to_string())
    }

    pub fn status(&self, provider: &str) -> Result<DeliveryStatus, Error> {
        let state = self.asked(provider)?;

        Ok(state.status.unwrap_or(DeliveryStatus::Delivered))
    }

    pub fn credit(&self, provider: &str) -> Result<Balance, Error> {
        Ok(self.asked(provider)?.balance.clone())
    }

    pub fn received(&self, provider: &str) -> Result<Vec<ReceivedMessage>, Error> {
        Ok(std::mem::take(&mut self.asked(provider)?.received))
    }

    /// The state, unless the test made the provider fail.
    fn asked(&self, provider: &str) -> Result<MutexGuard<'_, State>, Error> {
        let state = self.state();
        if let Some(error) = state.answers.get(provider).or_else(|| state.answers.get(ALL)) {
            return Err(Error::Request {
                provider: provider.into(),
                reason: error.reason().into(),
                failure: error.failure(),
            });
        }

        Ok(state)
    }
}

/// Records the application's messages in a test, in place of sending them. See [`fake`].
pub struct PayamakFake {
    service: Arc<Service>,
    recording: Arc<Recording>,
}

/// Records the application's messages in a test, in place of sending them, until the value is dropped. A message still
/// fails when its number or its template is wrong.
///
/// ```
/// # use laravel::Application;
/// # use laravel_payamak::PayamakServiceProvider;
/// # fn app() -> Application {
/// #     Application::configure().with_providers(|providers| { providers.add(PayamakServiceProvider::new()); }).create()
/// # }
/// # tokio::runtime::Runtime::new().unwrap().block_on(app().scope(async || {
/// let sms = laravel_payamak::fake().await;
///
/// laravel_payamak::to("09121234567").send("سلام").await.unwrap();
///
/// sms.assert_sent(|sent| sent.to == "09121234567" && sent.message.text == "سلام");
/// # }));
/// ```
///
/// # Panics
///
/// Panics outside an application with [`PayamakServiceProvider`](crate::PayamakServiceProvider).
pub async fn fake() -> PayamakFake {
    let service = service().await;
    let recording = Arc::new(Recording::default());
    service.set_fake(Some(Arc::clone(&recording)));

    PayamakFake {
        service: service.into(),
        recording,
    }
}

impl PayamakFake {
    /// Makes every provider reject messages.
    pub fn fail(&self) -> &Self {
        self.fail_at(ALL)
    }

    /// Makes one provider reject messages. Failover then goes on to the next one.
    pub fn fail_at(&self, provider: &str) -> &Self {
        self.fail_at_with(provider, Failure::Rejected)
    }

    /// Makes every provider reject messages with this kind of failure, such as [`Failure::NoCredit`].
    pub fn fail_with(&self, failure: Failure) -> &Self {
        self.fail_at_with(ALL, failure)
    }

    /// Makes one provider reject messages with this kind of failure.
    pub fn fail_at_with(&self, provider: &str, failure: Failure) -> &Self {
        self.set(
            provider,
            ProviderError::Rejected(failure, "the test's provider failed".into()),
        )
    }

    /// Makes every provider answer that the number is the problem.
    pub fn refuse(&self) -> &Self {
        self.refuse_at(ALL)
    }

    /// Makes one provider answer that the number is the problem.
    pub fn refuse_at(&self, provider: &str) -> &Self {
        self.set(
            provider,
            ProviderError::Refused("the test's provider refused the number".into()),
        )
    }

    /// Makes every provider take messages without an answer, as in a timeout.
    pub fn lose_answer(&self) -> &Self {
        self.lose_answer_at(ALL)
    }

    /// Makes one provider take messages without an answer, as in a timeout.
    pub fn lose_answer_at(&self, provider: &str) -> &Self {
        self.set(
            provider,
            ProviderError::Unknown("the test's provider didn't answer".into()),
        )
    }

    /// Makes every provider accept messages again.
    pub fn work(&self) -> &Self {
        self.recording.state().answers.clear();
        self
    }

    fn set(&self, provider: &str, error: ProviderError) -> &Self {
        self.recording.state().answers.insert(provider.into(), error);
        self
    }

    /// Makes [`status`](crate::status) answer this for every message. It answers [`DeliveryStatus::Delivered`] otherwise.
    pub fn report(&self, status: DeliveryStatus) -> &Self {
        self.recording.state().status = Some(status);
        self
    }

    /// Makes [`credit`](crate::credit) answer this for every provider.
    pub fn credit(&self, balance: Balance) -> &Self {
        self.recording.state().balance = balance;
        self
    }

    /// Makes [`received`](crate::received) answer these messages, once.
    pub fn receive(&self, messages: impl IntoIterator<Item = ReceivedMessage>) -> &Self {
        self.recording.state().received.extend(messages);
        self
    }

    /// The accepted messages, in order.
    pub fn sent(&self) -> Vec<Sent> {
        self.recording.state().sent.clone()
    }

    /// Fails the test unless `matches` accepts one of the messages.
    ///
    /// # Panics
    ///
    /// Panics when no message matches.
    #[track_caller]
    pub fn assert_sent(&self, matches: impl Fn(&Sent) -> bool) -> &Self {
        let sent = self.sent();
        assert!(
            sent.iter().any(matches),
            "no text message matches. The application sent {sent:?}"
        );
        self
    }

    /// Fails the test unless this many messages were sent.
    ///
    /// # Panics
    ///
    /// Panics when the count is different.
    #[track_caller]
    pub fn assert_sent_count(&self, count: usize) -> &Self {
        let sent = self.sent();
        assert_eq!(sent.len(), count, "the application sent {sent:?}");
        self
    }

    /// Fails the test if a message was sent.
    ///
    /// # Panics
    ///
    /// Panics when a message was sent.
    #[track_caller]
    pub fn assert_nothing_sent(&self) -> &Self {
        self.assert_sent_count(0)
    }
}

impl Drop for PayamakFake {
    fn drop(&mut self) {
        self.service.set_fake(None);
    }
}
