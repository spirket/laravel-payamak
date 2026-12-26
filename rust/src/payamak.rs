use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, PoisonError};

use laravel::event::Event;

use crate::config::check_template;
use crate::fake::Recording;
use crate::message::{fill, normalize};
use crate::provider::AnyProvider;
use crate::providers::{FAKE, included};
use crate::{Attempt, Delivery, Error, Message, Param, PayamakConfig, ProviderError, Template, inbox};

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
    fake: Mutex<Option<Arc<Recording>>>,
}

impl Service {
    pub fn new(custom: BTreeMap<String, Arc<dyn AnyProvider>>) -> Self {
        Self {
            custom,
            fake: Mutex::new(None),
        }
    }

    pub fn set_fake(&self, recording: Option<Arc<Recording>>) {
        *self.fake.lock().unwrap_or_else(PoisonError::into_inner) = recording;
    }

    fn fake(&self) -> Option<Arc<Recording>> {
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

    /// Changes [`PayamakConfig::allow_duplicates`] for this message.
    pub fn allow_duplicates(mut self, allow: bool) -> Self {
        self.allow_duplicates = Some(allow);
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

    /// Sends the template that [`PayamakConfig::templates`] has under this name. A name that isn't there goes to the first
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
        let config = laravel::config().section::<PayamakConfig>().clone();
        let to = normalize(&self.to)?;
        message.check()?;
        let deliveries = plan(
            &service,
            &config,
            &to,
            &message,
            self.failover.as_ref().unwrap_or(&config.failover),
        )?;
        let allow_duplicates = self.allow_duplicates.unwrap_or(config.allow_duplicates);

        let fake = service.fake();
        let sender = Sender {
            service: &service,
            config: &config,
            message: &message,
            fake: fake.as_deref(),
        };
        let result = sender.run(&deliveries, allow_duplicates).await;
        if fake.is_none() {
            record(&config, to, message, &result).await;
        }

        result
    }
}

/// Lists the message's providers, each with its version of the message. It finds mistakes before any provider is asked,
/// so a wrong template doesn't wait for the day that failover is needed.
fn plan(
    service: &Service,
    config: &PayamakConfig,
    to: &str,
    message: &Message,
    failover: &[String],
) -> Result<Vec<(String, Delivery)>, Error> {
    let first = message.provider.as_ref().unwrap_or(&config.provider);
    let mut names = vec![first];
    if first != FAKE {
        for name in failover {
            if !names.contains(&name) {
                names.push(name);
            }
        }
    }

    let mut deliveries = Vec::new();
    for (i, &name) in names.iter().enumerate() {
        config.check_provider(service, name)?;
        if i > 0 && name == FAKE {
            return Err(Error::Invalid(
                "failover can't use fake, because it sends nothing".into(),
            ));
        }
        let Some(template) = &message.template else {
            deliveries.push((name.clone(), Delivery::text(message.id, to, message.text.clone())));
            continue;
        };
        if name == FAKE {
            let params = message.vars.iter().map(|(name, value)| Param {
                name: name.clone(),
                value: value.clone(),
            });
            let mut delivery = Delivery::text(message.id, to, String::new());
            delivery.template = Some(template.clone());
            delivery.params = params.collect();
            deliveries.push((name.clone(), delivery));
            continue;
        }

        let versions = config.templates.get(template);
        let own_name;
        let version = match versions.and_then(|versions| versions.get(name)) {
            Some(version) => version,
            None if versions.is_none() && i == 0 => {
                own_name = Template::id(template);
                check_template(service, template, name, &own_name)?;
                &own_name
            }
            None => continue,
        };
        let positional = included(name).is_some_and(|provider| provider.positional);
        deliveries.push((name.clone(), fill(version, template, name, positional, message, to)?));
    }
    if deliveries.is_empty() {
        let names = names.iter().map(|name| name.as_str()).collect::<Vec<_>>().join(" or ");
        let template = message.template.as_deref().unwrap_or_default();

        return Err(Error::Invalid(format!(
            "the template `{template}` has no version for {names}"
        )));
    }

    Ok(deliveries)
}

/// Sends one message.
struct Sender<'a> {
    service: &'a Service,
    config: &'a PayamakConfig,
    message: &'a Message,
    fake: Option<&'a Recording>,
}

impl Sender<'_> {
    /// Tries the providers in order until one accepts the message.
    async fn run(&self, deliveries: &[(String, Delivery)], allow_duplicates: bool) -> Result<Receipt, Error> {
        let mut attempts = Vec::new();
        let mut unconfirmed = false;
        let mut recipient = false;
        for (i, (name, delivery)) in deliveries.iter().enumerate() {
            let error = match self.send(name, delivery).await {
                Ok(id) => {
                    return Ok(Receipt {
                        provider: name.clone(),
                        id,
                    });
                }
                Err(error) => error,
            };

            let reason = error.reason().to_owned();
            attempts.push(Attempt {
                provider: name.clone(),
                reason: reason.clone(),
            });
            let go_on = match error {
                ProviderError::Rejected(_) => true,
                ProviderError::Refused(_) => {
                    recipient = true;
                    false
                }
                ProviderError::Unknown(_) => {
                    unconfirmed = true;
                    allow_duplicates
                }
            };
            if !go_on {
                break;
            }
            if let Some((next, _)) = deliveries.get(i + 1) {
                tracing::warn!(provider = %name, %reason, %next, "A provider didn't send a text message, so the next one gets it.");
            }
        }

        Err(if unconfirmed {
            Error::Unconfirmed { attempts }
        } else {
            Error::Failed { attempts, recipient }
        })
    }

    async fn send(&self, name: &str, delivery: &Delivery) -> Result<String, ProviderError> {
        if let Some(fake) = self.fake {
            return fake.answer(name, delivery, self.message);
        }
        if let Some(custom) = self.service.custom.get(name) {
            return custom.send_boxed(delivery).await;
        }
        if let Some(provider) = included(name) {
            return provider.send(&self.config.api(provider), delivery).await;
        }

        const NOTE: &str = "PAYAMAK_PROVIDER is fake, so this text message was only written here.";
        match &delivery.template {
            Some(template) => {
                let vars: BTreeMap<&str, &str> = delivery
                    .params
                    .iter()
                    .map(|param| (param.name.as_str(), param.value.as_str()))
                    .collect();
                tracing::info!(to = %delivery.to, %template, ?vars, "{NOTE}");
            }
            None => tracing::info!(to = %delivery.to, text = %delivery.text, "{NOTE}"),
        }

        match self.config.fake_result.as_str() {
            "failed" => Err(ProviderError::Rejected("PAYAMAK_FAKE_RESULT is failed".into())),
            "unconfirmed" => Err(ProviderError::Unknown("PAYAMAK_FAKE_RESULT is unconfirmed".into())),
            _ => Ok(delivery.id.to_string()),
        }
    }
}

/// Stores the message and dispatches its event. The message is out by now, so a mistake here is only reported: an error
/// would make the queue send the message again.
async fn record(config: &PayamakConfig, to: String, message: Message, result: &Result<Receipt, Error>) {
    if config.stores()
        && let Err(error) = inbox::store(&to, &message, result).await
    {
        laravel::report(error.context(
            "a text message couldn't be stored in payamak_messages. Run the migrations, or set PAYAMAK_STORE=false",
        ));
    }

    let dispatched = match result {
        Ok(receipt) => {
            MessageSent {
                to,
                message,
                receipt: receipt.clone(),
            }
            .dispatch()
            .await
        }
        Err(error) => {
            MessageFailed {
                to,
                message,
                error: error.clone(),
            }
            .dispatch()
            .await
        }
    };
    if let Err(error) = dispatched {
        laravel::report(error);
    }
}
