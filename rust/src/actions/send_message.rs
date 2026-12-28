use std::collections::BTreeMap;

use super::{Record, Recorder};
use crate::config::check_template;
use crate::fake::Recording;
use crate::message::{fill, normalize};
use crate::payamak::{Options, Service};
use crate::providers::{FAKE, Included, included};
use crate::{Attempt, Delivery, Error, Message, Param, PayamakConfig, ProviderError, Receipt, Template};

/// Sends one message, through the next provider when one fails.
pub(crate) async fn send_message(
    service: &Service,
    number: &str,
    message: Message,
    options: &Options,
) -> Result<Receipt, Error> {
    let config = service.config().await?;
    let to = normalize(number)?;
    let deliveries = plan(service, &config, &to, &message, options).await?;
    let allow_duplicates = options.allow_duplicates.unwrap_or(config.allow_duplicates);

    let fake = service.fake();
    let sender = Sender {
        service,
        config: &config,
        message: &message,
        fake: fake.as_deref(),
    };
    let (result, attempts) = match sender.run(&deliveries, allow_duplicates).await {
        Ok((receipt, attempts)) => (Ok(receipt), attempts),
        Err(error) => (Err(error), Vec::new()),
    };
    if fake.is_none() {
        let record = Record {
            to,
            message,
            result: result.clone(),
            attempts,
        };
        let mut recorder = Recorder::new(&config);
        recorder.add(record).await;
        recorder.finish().await;
    }

    result
}

/// Lists the message's providers, each with its version of the message. It finds mistakes before any provider is asked,
/// so a wrong template doesn't wait for the day that failover is needed.
pub(super) async fn plan(
    service: &Service,
    config: &PayamakConfig,
    to: &str,
    message: &Message,
    options: &Options,
) -> Result<Vec<(String, Delivery)>, Error> {
    let at = options.at;
    message.check()?;
    if at.is_some() && message.voice {
        return Err(Error::Invalid("a call can't wait for a time".into()));
    }
    if at.is_some_and(|at| at <= laravel::now().timestamp()) {
        return Err(Error::Invalid("the time of the message is in the past".into()));
    }

    let first = message.provider.as_ref().unwrap_or(&config.provider);
    let mut names = vec![first];
    if first != FAKE {
        // An admin can turn off an account that the code names. The first one that is on then takes its place.
        let instead = config.is_disabled(first).then_some(&config.provider);
        for name in instead
            .into_iter()
            .chain(options.failover.as_ref().unwrap_or(&config.failover))
        {
            if !names.contains(&name) {
                names.push(name);
            }
        }
    }
    if names.iter().all(|name| config.is_disabled(name)) {
        return Err(Error::Invalid(
            "every account that could send this message is disabled".into(),
        ));
    }

    let versions = match &message.template {
        Some(template) if first != FAKE => versions(service, config, template).await?,
        _ => None,
    };
    let mut deliveries = Vec::new();
    let mut cannot = Vec::new();
    let mut add = |name: &String, mut delivery: Delivery| {
        delivery.voice = message.voice;
        delivery.at = at;
        let reason = if message.voice {
            cannot_call(service, name, &delivery)
        } else if at.is_some() {
            cannot_wait(service, name, &delivery)
        } else {
            None
        };
        match reason {
            Some(reason) => cannot.push(reason),
            None => deliveries.push((name.clone(), delivery)),
        }
    };
    for (i, &name) in names.iter().enumerate() {
        if config.is_disabled(name) {
            continue;
        }
        config.check_provider(service, name)?;
        if i > 0 && name == FAKE {
            return Err(Error::Invalid(
                "failover can't use fake, because it sends nothing".into(),
            ));
        }
        let Some(template) = &message.template else {
            let delivery = Delivery::text(message.id, to, message.text.clone());
            add(name, delivery);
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
            add(name, delivery);
            continue;
        }

        let own_name;
        let version = match versions.as_ref().and_then(|versions| versions.get(name)) {
            Some(version) => version,
            None if versions.is_none() && i == 0 => {
                own_name = Template::id(template);
                &own_name
            }
            None => continue,
        };
        check_template(service, template, name, version)?;
        let positional = included(name).is_some_and(|provider| provider.positional);
        add(name, fill(version, template, name, positional, message, to)?);
    }
    if deliveries.is_empty() && !cannot.is_empty() {
        let what = if message.voice {
            "make this call"
        } else {
            "send this message later"
        };

        return Err(Error::Invalid(format!("no provider can {what}: {}", cannot.join("; "))));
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

/// Finds a template's versions. There are none when it isn't in the settings and the application didn't find it either.
async fn versions(
    service: &Service,
    config: &PayamakConfig,
    name: &str,
) -> Result<Option<BTreeMap<String, Template>>, Error> {
    if let Some(templates) = &service.templates {
        let found = templates
            .find_boxed(name)
            .await
            .map_err(|error| Error::Template(format!("the template `{name}` couldn't be read: {error}")))?;
        if !found.is_empty() {
            return Ok(Some(found));
        }
    }

    Ok(config.templates.get(name).cloned())
}

/// Says why the provider can't keep this message until its time.
fn cannot_wait(service: &Service, name: &str, delivery: &Delivery) -> Option<String> {
    if service.custom.contains_key(name) {
        return Some(format!("{name} can't send at a later time"));
    }

    included(name).and_then(|provider| provider.cannot_wait(delivery))
}

/// Says why the provider can't make this call.
fn cannot_call(service: &Service, name: &str, delivery: &Delivery) -> Option<String> {
    if let Some(custom) = service.custom.get(name) {
        return (!custom.calls()).then(|| format!("{name} has no voice calls"));
    }

    included(name).and_then(|provider| provider.cannot_call(delivery))
}

/// The error of a message that no provider accepted.
pub(super) fn failure(attempts: Vec<Attempt>, unconfirmed: bool, recipient: bool) -> Error {
    if unconfirmed {
        Error::Unconfirmed { attempts }
    } else {
        Error::Failed { attempts, recipient }
    }
}

/// Sends messages with the same content.
pub(super) struct Sender<'a> {
    pub service: &'a Service,
    pub config: &'a PayamakConfig,
    pub message: &'a Message,
    pub fake: Option<&'a Recording>,
}

impl Sender<'_> {
    /// Tries the providers in order until one accepts the message. The attempts are the ones before it.
    async fn run(
        &self,
        deliveries: &[(String, Delivery)],
        allow_duplicates: bool,
    ) -> Result<(Receipt, Vec<Attempt>), Error> {
        let mut attempts = Vec::new();
        let mut unconfirmed = false;
        let mut recipient = false;
        for (i, (name, delivery)) in deliveries.iter().enumerate() {
            let error = match self.send(name, delivery).await {
                Ok(id) => {
                    let provider = name.clone();

                    return Ok((Receipt { provider, id }, attempts));
                }
                Err(error) => error,
            };

            attempts.push(Attempt::new(name, &error));
            let go_on = match &error {
                ProviderError::Rejected(..) => true,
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
                tracing::warn!(provider = %name, reason = error.reason(), failure = %error.failure(), %next, "A provider didn't send a text message, so the next one gets it.");
            }
        }

        Err(failure(attempts, unconfirmed, recipient))
    }

    /// How many numbers one request to the provider can have.
    pub fn at_once(&self, name: &str) -> usize {
        self.included(name).map_or(1, |provider| provider.at_once)
    }

    /// Sends one text to at most [`at_once`](Self::at_once) numbers, and returns a result for each.
    pub async fn send_some(&self, name: &str, deliveries: &[Delivery]) -> Vec<Result<String, ProviderError>> {
        if let Some(provider) = self.included(name) {
            return provider.send_some(&self.config.api(provider, false), deliveries).await;
        }

        let mut results = Vec::with_capacity(deliveries.len());
        for delivery in deliveries {
            results.push(self.send(name, delivery).await);
        }

        results
    }

    /// The provider of this package that gets the messages, unless a fake or the application's own provider does.
    fn included(&self, name: &str) -> Option<&'static Included> {
        if self.fake.is_some() || self.service.custom.contains_key(name) {
            return None;
        }

        included(name)
    }

    async fn send(&self, name: &str, delivery: &Delivery) -> Result<String, ProviderError> {
        if let Some(fake) = self.fake {
            return fake.answer(name, delivery, self.message);
        }
        if let Some(custom) = self.service.custom.get(name) {
            return custom.send_boxed(delivery).await;
        }
        if let Some(provider) = included(name) {
            return provider
                .send(&self.config.api(provider, delivery.voice), delivery)
                .await;
        }

        const NOTE: &str = "PAYAMAK_PROVIDER is fake, so this text message was only written here.";
        match &delivery.template {
            Some(template) => {
                let vars: BTreeMap<&str, &str> = delivery
                    .params
                    .iter()
                    .map(|param| (param.name.as_str(), param.value.as_str()))
                    .collect();
                tracing::info!(to = %delivery.to, %template, ?vars, voice = delivery.voice, at = delivery.at.map(tracing::field::display), "{NOTE}");
            }
            None => {
                tracing::info!(to = %delivery.to, text = %delivery.text, voice = delivery.voice, at = delivery.at.map(tracing::field::display), "{NOTE}");
            }
        }

        match self.config.fake_result.as_str() {
            "failed" => Err(ProviderError::rejected("PAYAMAK_FAKE_RESULT is failed")),
            "unconfirmed" => Err(ProviderError::Unknown("PAYAMAK_FAKE_RESULT is unconfirmed".into())),
            _ => Ok(delivery.id.to_string()),
        }
    }
}
