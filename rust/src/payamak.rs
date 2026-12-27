use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, PoisonError};

use laravel::event::Event;
use laravel::time::Timestamp;

use crate::actions::send_message;
use crate::fake::Recording;
use crate::provider::AnyProvider;
use crate::templates::AnyTemplates;
use crate::{Error, Message};

/// Says who sent a message.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Receipt {
    /// The provider's name.
    pub provider: String,
    /// The provider's number for the message, for support or for its delivery reports.
    pub id: String,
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
    fake: Mutex<Option<Arc<Recording>>>,
}

impl Service {
    pub fn new(custom: BTreeMap<String, Arc<dyn AnyProvider>>, templates: Option<Arc<dyn AnyTemplates>>) -> Self {
        Self {
            custom,
            templates,
            fake: Mutex::new(None),
        }
    }

    pub fn set_fake(&self, recording: Option<Arc<Recording>>) {
        *self.fake.lock().unwrap_or_else(PoisonError::into_inner) = recording;
    }

    pub fn fake(&self) -> Option<Arc<Recording>> {
        self.fake.lock().unwrap_or_else(PoisonError::into_inner).clone()
    }
}

/// A message that has a number and no content yet.
#[derive(Clone, Debug)]
#[must_use = "a message goes out only with `send` or `template`"]
pub struct Pending {
    to: String,
    provider: Option<String>,
    failover: Option<Vec<String>>,
    allow_duplicates: Option<bool>,
    at: Option<Timestamp>,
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
    Pending {
        to: number.into(),
        provider: None,
        failover: None,
        allow_duplicates: None,
        at: None,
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
        self.failover = Some(providers.into_iter().map(Into::into).collect());
        self
    }

    /// Turns failover off for this message.
    pub fn without_failover(mut self) -> Self {
        self.failover = Some(Vec::new());
        self
    }

    /// Changes [`PayamakConfig::allow_duplicates`](crate::PayamakConfig::allow_duplicates) for this message.
    pub fn allow_duplicates(mut self, allow: bool) -> Self {
        self.allow_duplicates = Some(allow);
        self
    }

    /// Makes the provider keep the message until this time, such as `laravel::now().plus(1.hour())`. Only text can wait, and
    /// providers that can't keep it are skipped. It is sent to the provider now, and this package can't take it back.
    pub fn at(mut self, time: impl Into<Timestamp>) -> Self {
        self.at = Some(time.into());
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
        let service = laravel::resolve::<Service>()
            .await
            .expect("the application should have PayamakServiceProvider among its providers");

        send_message(
            &service,
            &self.to,
            message,
            self.failover.as_deref(),
            self.allow_duplicates,
            self.at,
        )
        .await
    }
}
