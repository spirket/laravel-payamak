use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, PoisonError};

use laravel::container::Inject;
use laravel::event::Event;
use laravel::time::Timestamp;

use crate::accounts::AnyAccounts;
use crate::actions::{send_each, send_message};
use crate::fake::Recording;
use crate::provider::AnyProvider;
use crate::templates::AnyTemplates;
use crate::{Attempt, Error, Message, PayamakConfig};

/// Says who sent a message.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Receipt {
    /// The provider's name.
    pub provider: String,
    /// The provider's number for the message, for support or for its delivery reports.
    pub id: String,
}

/// What became of a text at one of the numbers that it went to.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct SendResult {
    /// The number, such as 09121234567.
    pub to: String,
    /// Who sent it, or why it wasn't sent.
    pub result: Result<Receipt, Error>,
}

/// The event of a message that a provider accepted.
#[derive(Clone, Debug, Event)]
pub struct MessageSent {
    /// The number, such as 09121234567.
    pub to: String,
    /// The message.
    pub message: Message,
    /// Who sent it.
    pub receipt: Receipt,
    /// The providers that failed before this one, in order. It is empty when the first one sent the message.
    pub attempts: Vec<Attempt>,
}

/// The event of a message that failed, or that no provider confirmed.
#[derive(Clone, Debug, Event)]
pub struct MessageFailed {
    /// The number, such as 09121234567.
    pub to: String,
    /// The message.
    pub message: Message,
    /// [`Error::Failed`] or [`Error::Unconfirmed`].
    pub error: Error,
}

/// What the package keeps in the application's container.
pub(crate) struct Service {
    pub custom: BTreeMap<String, Arc<dyn AnyProvider>>,
    pub templates: Option<Arc<dyn AnyTemplates>>,
    accounts: Option<Arc<dyn AnyAccounts>>,
    fake: Mutex<Option<Arc<Recording>>>,
}

impl Service {
    pub fn new(
        custom: BTreeMap<String, Arc<dyn AnyProvider>>,
        templates: Option<Arc<dyn AnyTemplates>>,
        accounts: Option<Arc<dyn AnyAccounts>>,
    ) -> Self {
        Self {
            custom,
            templates,
            accounts,
            fake: Mutex::new(None),
        }
    }

    /// The settings for one message or question, with the accounts that the application has at this moment. Nothing keeps
    /// them after it.
    pub async fn config(&self) -> Result<PayamakConfig, Error> {
        let config = laravel::config().section::<PayamakConfig>().clone();
        let Some(accounts) = &self.accounts else {
            return Ok(config);
        };
        let found = accounts
            .find_boxed()
            .await
            .map_err(|error| Error::Accounts(format!("the accounts couldn't be read: {error}")))?;
        if found.is_empty() {
            return Ok(config);
        }

        config.with_accounts(self, found)
    }

    pub fn set_fake(&self, recording: Option<Arc<Recording>>) {
        *self.fake.lock().unwrap_or_else(PoisonError::into_inner) = recording;
    }

    pub fn fake(&self) -> Option<Arc<Recording>> {
        self.fake.lock().unwrap_or_else(PoisonError::into_inner).clone()
    }
}

pub(crate) async fn service() -> Inject<Service> {
    laravel::resolve::<Service>()
        .await
        .expect("the application should have PayamakServiceProvider among its providers")
}

/// What an application chooses for one message.
#[derive(Clone, Debug, Default)]
pub(crate) struct Options {
    pub failover: Option<Vec<String>>,
    pub allow_duplicates: Option<bool>,
    pub at: Option<Timestamp>,
}

/// A message that has a number and no content yet.
#[derive(Clone, Debug)]
#[must_use = "a message goes out only with `send` or `template`"]
pub struct Pending {
    to: Vec<String>,
    provider: Option<String>,
    options: Options,
}

/// Starts a message to an Iranian mobile number. It can have Persian digits, spaces, and +98.
///
/// ```no_run
/// # async fn example() -> laravel::Result<()> {
/// laravel_payamak::to("09121234567").send("سفارش شما ارسال شد.").await?;
/// laravel_payamak::to("09121234567").template("login", [("code", "1234")]).await?;
/// # Ok(())
/// # }
/// ```
pub fn to(number: impl Into<String>) -> Pending {
    to_many([number])
}

/// Starts a text to many numbers, which [`send_each`](Pending::send_each) sends. A number that is there twice gets it once.
///
/// ```no_run
/// # async fn example() -> laravel::Result<()> {
/// let results = laravel_payamak::to_many(["09121234567", "09351234567"]).send_each("فردا تعطیل هستیم.").await?;
/// for sent in &results {
///     if let Err(error) = &sent.result {
///         println!("{}: {error}", sent.to);
///     }
/// }
/// # Ok(())
/// # }
/// ```
pub fn to_many<S: Into<String>>(numbers: impl IntoIterator<Item = S>) -> Pending {
    Pending {
        to: numbers.into_iter().map(Into::into).collect(),
        provider: None,
        options: Options::default(),
    }
}

impl Pending {
    /// Sends the message through this provider first. The failover providers still follow.
    pub fn via(mut self, provider: impl Into<String>) -> Self {
        self.provider = Some(provider.into());
        self
    }

    /// Sets the providers to try after the first one, for this message.
    pub fn failover<S: Into<String>>(mut self, providers: impl IntoIterator<Item = S>) -> Self {
        self.options.failover = Some(providers.into_iter().map(Into::into).collect());
        self
    }

    /// Turns failover off for this message.
    pub fn without_failover(mut self) -> Self {
        self.options.failover = Some(Vec::new());
        self
    }

    /// Changes [`PayamakConfig::allow_duplicates`](crate::PayamakConfig::allow_duplicates) for this message.
    pub fn allow_duplicates(mut self, allow: bool) -> Self {
        self.options.allow_duplicates = Some(allow);
        self
    }

    /// Makes the provider keep the message until this time, such as `laravel::now().plus(1.hour())`. Only text can wait, and
    /// providers that can't keep it are skipped. It is sent to the provider now, and this package can't take it back.
    pub fn at(mut self, time: impl Into<Timestamp>) -> Self {
        self.options.at = Some(time.into());
        self
    }

    /// Sends text and returns once a provider accepts it.
    ///
    /// # Errors
    ///
    /// Returns each kind of [`Error`].
    ///
    /// # Panics
    ///
    /// Panics outside an application with [`PayamakServiceProvider`](crate::PayamakServiceProvider).
    pub async fn send(self, text: impl Into<String>) -> Result<Receipt, Error> {
        self.message(Message::text(text)).await
    }

    /// Sends one text to every number of [`to_many`], and returns what became of it at each number, in order. Providers that
    /// can take many numbers get them in one request. The next provider gets only the numbers that weren't sent. Each number
    /// has its own row and its own event.
    ///
    /// # Errors
    ///
    /// Returns [`Error::Invalid`] or [`Error::Template`] when nothing was sent, such as when one of the numbers is wrong. What
    /// happens at a provider is in the results.
    ///
    /// # Panics
    ///
    /// Panics outside an application with [`PayamakServiceProvider`](crate::PayamakServiceProvider).
    pub async fn send_each(self, text: impl Into<String>) -> Result<Vec<SendResult>, Error> {
        self.message_each(Message::text(text)).await
    }

    /// Sends a text that you made to every number of [`to_many`], as [`send_each`](Self::send_each) does. The first number's
    /// message has the [`Message::id`], and the others count up from it.
    ///
    /// # Errors
    ///
    /// Returns what [`send_each`](Self::send_each) returns.
    ///
    /// # Panics
    ///
    /// Panics outside an application with [`PayamakServiceProvider`](crate::PayamakServiceProvider).
    pub async fn message_each(mut self, mut message: Message) -> Result<Vec<SendResult>, Error> {
        if let Some(provider) = self.provider.take() {
            message.provider = Some(provider);
        }

        send_each(&*service().await, &self.to, message, &self.options).await
    }

    /// Sends the template that [`PayamakConfig::templates`](crate::PayamakConfig::templates) has under this name. A name that isn't there goes to the first
    /// provider as it is, as the template's own name or number.
    ///
    /// # Errors
    ///
    /// Returns each kind of [`Error`].
    ///
    /// # Panics
    ///
    /// Panics outside an application with [`PayamakServiceProvider`](crate::PayamakServiceProvider).
    pub async fn template<K: Into<String>, V: ToString>(
        self,
        name: impl Into<String>,
        vars: impl IntoIterator<Item = (K, V)>,
    ) -> Result<Receipt, Error> {
        let message = Message::template(name, vars);

        self.message(message).await
    }

    /// Calls the number and reads the text to the person who answers. Providers that can't make the call are skipped: some
    /// have no voice calls, and some read only a code, such as `1234`. It returns once a provider accepts the call, not once
    /// someone answers it.
    ///
    /// # Errors
    ///
    /// Returns each kind of [`Error`].
    ///
    /// # Panics
    ///
    /// Panics outside an application with [`PayamakServiceProvider`](crate::PayamakServiceProvider).
    pub async fn call(self, text: impl Into<String>) -> Result<Receipt, Error> {
        self.message(Message::call(text)).await
    }

    /// Calls the number and reads a template of [`template`](Self::template).
    ///
    /// # Errors
    ///
    /// Returns each kind of [`Error`].
    ///
    /// # Panics
    ///
    /// Panics outside an application with [`PayamakServiceProvider`](crate::PayamakServiceProvider).
    pub async fn call_template<K: Into<String>, V: ToString>(
        self,
        name: impl Into<String>,
        vars: impl IntoIterator<Item = (K, V)>,
    ) -> Result<Receipt, Error> {
        let message = Message::call_template(name, vars);

        self.message(message).await
    }

    /// Sends a message that you made. A [`Message::id`] that you keep lets some providers recognize the message when you
    /// send it again.
    ///
    /// # Errors
    ///
    /// Returns each kind of [`Error`].
    ///
    /// # Panics
    ///
    /// Panics outside an application with [`PayamakServiceProvider`](crate::PayamakServiceProvider).
    pub async fn message(mut self, mut message: Message) -> Result<Receipt, Error> {
        if let Some(provider) = self.provider.take() {
            message.provider = Some(provider);
        }
        let [number] = self.to.as_slice() else {
            return Err(Error::Invalid(
                "a message goes to one number, and only send_each sends a text to more".into(),
            ));
        };

        send_message(&*service().await, number, message, &self.options).await
    }
}
