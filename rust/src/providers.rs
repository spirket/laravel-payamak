mod amoot;
mod asanak;
mod farazsms;
mod ghasedak;
mod ippanel;
mod kavenegar;
mod magfa;
mod mediana;
mod msgway;
mod najva;
mod niksms;
mod payamakpanel;
mod payamresan;
mod raygansms;
mod smsir;

use std::collections::BTreeMap;
use std::pin::Pin;

use serde_json::Value;

use crate::api::{Api, scalar};
use crate::config::is_number;
use crate::provider::Sending;
use crate::{Balance, Delivery, DeliveryStatus, ProviderError, ReceivedMessage};

/// The provider that sends nothing.
pub(crate) const FAKE: &str = "fake";

/// The providers in this package. A new one needs its own module and a line here.
pub(crate) const PROVIDERS: [Included; 16] = [
    kavenegar::PROVIDER,
    smsir::PROVIDER,
    payamakpanel::MELIPAYAMAK,
    payamakpanel::FARAPAYAMAK,
    farazsms::PROVIDER,
    payamresan::PROVIDER,
    niksms::PROVIDER,
    ghasedak::PROVIDER,
    magfa::PROVIDER,
    ippanel::PROVIDER,
    asanak::PROVIDER,
    amoot::PROVIDER,
    msgway::PROVIDER,
    najva::PROVIDER,
    mediana::PROVIDER,
    raygansms::PROVIDER,
];

type Call = for<'a> fn(&'a Api, &'a Delivery) -> Sending<'a>;

/// What became of each number of a request, in order. An error on the outside is about the whole request.
type Results = Result<Vec<Result<String, ProviderError>>, ProviderError>;

/// Sends one text to some numbers in one request.
type Many = for<'a> fn(&'a Api, &'a [Delivery]) -> Pin<Box<dyn Future<Output = Results> + Send + 'a>>;

type Asking<'a, T> = Pin<Box<dyn Future<Output = Result<T, ProviderError>> + Send + 'a>>;

/// Asks a provider a question that sends nothing. The text is the ID of the message that it is about, if there is one.
pub(crate) type Ask<T> = for<'a> fn(&'a Api, &'a str) -> Asking<'a, T>;

/// One provider's API.
pub(crate) struct Included {
    pub name: &'static str,
    pub url: &'static str,
    /// The end of the name of the variable that has the key.
    pub key: &'static str,
    pub username: bool,
    pub numeric_sender: bool,
    /// Whether text needs the sender.
    pub needs_sender: bool,
    /// Whether the provider sends text, and not only templates.
    pub texts: bool,
    pub templates: bool,
    pub numeric_templates: bool,
    pub templates_need_sender: bool,
    /// Whether the provider gets a template's values by their order, without names.
    pub positional: bool,
    /// Whether the provider makes voice calls. `send` gets them too.
    pub calls: bool,
    /// The address for calls, when it isn't `url`.
    pub call_url: Option<&'static str>,
    /// Whether a call can read a template.
    pub calls_with_templates: bool,
    /// Whether a call reads only a code, and no other text.
    pub calls_read_codes: bool,
    /// Whether text can wait at the provider until [`Delivery::at`].
    pub schedules: bool,
    /// Asks what became of a message. There is none when the provider can't tell, or its documentation doesn't say what the
    /// answer means. So are `credit` and `received`.
    pub status: Option<Ask<DeliveryStatus>>,
    pub credit: Option<Ask<Balance>>,
    pub received: Option<Ask<Vec<ReceivedMessage>>>,
    pub send: Call,
    /// Sends one text to up to `at_once` numbers in one request. There is none when the provider can't, or when it has one ID
    /// for all of them, which no delivery report can be asked with.
    pub many: Option<Many>,
    pub at_once: usize,
    /// Asks what became of a message whose answer is missing, if the provider can tell.
    pub confirm: Option<Call>,
}

impl Included {
    const fn new(name: &'static str, url: &'static str, send: Call) -> Self {
        Self {
            name,
            url,
            key: "API_KEY",
            username: false,
            numeric_sender: false,
            needs_sender: true,
            texts: true,
            templates: true,
            numeric_templates: false,
            templates_need_sender: false,
            positional: false,
            calls: false,
            call_url: None,
            calls_with_templates: false,
            calls_read_codes: false,
            schedules: false,
            status: None,
            credit: None,
            received: None,
            send,
            many: None,
            at_once: 1,
            confirm: None,
        }
    }

    /// Says why the provider can't keep this message until its time.
    pub(crate) fn cannot_wait(&self, delivery: &Delivery) -> Option<String> {
        let reason = if !self.schedules {
            "can't send at a later time"
        } else if delivery.template.is_some() {
            "can't send a template at a later time, so give the template a text for it"
        } else {
            return None;
        };

        Some(format!("{} {reason}", self.name))
    }

    /// Says why the provider can't make this call.
    pub(crate) fn cannot_call(&self, delivery: &Delivery) -> Option<String> {
        let is_template = delivery.template.is_some();
        let reason = if !self.calls {
            "has no voice calls"
        } else if !is_template && !self.texts {
            "sends only templates"
        } else if is_template && !self.calls_with_templates {
            "can't read a template in a call, so give the template a text for it"
        } else if !is_template && self.calls_read_codes && !is_number(&delivery.text) {
            "reads only a code in a call, so the text must have only digits"
        } else {
            return None;
        };

        Some(format!("{} {reason}", self.name))
    }

    /// Sends a message. When the answer is missing, it asks the provider what became of the message.
    pub(crate) async fn send(&self, api: &Api, delivery: &Delivery) -> Result<String, ProviderError> {
        self.check(api, delivery)?;

        let result = (self.send)(api, delivery).await;
        let (Err(ProviderError::Unknown(_)), Some(confirm)) = (&result, self.confirm) else {
            return result;
        };

        match confirm(api, delivery).await {
            Err(ProviderError::Unknown(_)) => result,
            confirmed => confirmed,
        }
    }

    /// Sends one text to some numbers, in one request when the provider can, and returns a result for each.
    pub(crate) async fn send_some(&self, api: &Api, deliveries: &[Delivery]) -> Vec<Result<String, ProviderError>> {
        let many = match self.many {
            Some(many) if deliveries.len() > 1 => many,
            _ => return self.send_one_by_one(api, deliveries).await,
        };
        let all = |error: ProviderError| vec![Err(error); deliveries.len()];
        if let Err(error) = self.check(api, &deliveries[0]) {
            return all(error);
        }

        let mut results = many(api, deliveries).await.unwrap_or_else(all);
        if results
            .iter()
            .all(|result| matches!(result, Err(ProviderError::Refused(_))))
        {
            // One wrong number can make a provider refuse the whole request.
            return self.send_one_by_one(api, deliveries).await;
        }
        let Some(confirm) = self.confirm else {
            return results;
        };
        for (result, delivery) in results.iter_mut().zip(deliveries) {
            if !matches!(result, Err(ProviderError::Unknown(_))) {
                continue;
            }
            match confirm(api, delivery).await {
                Err(ProviderError::Unknown(_)) => break,
                confirmed => *result = confirmed,
            }
        }

        results
    }

    async fn send_one_by_one(&self, api: &Api, deliveries: &[Delivery]) -> Vec<Result<String, ProviderError>> {
        let mut results = Vec::with_capacity(deliveries.len());
        for delivery in deliveries {
            results.push(self.send(api, delivery).await);
        }

        results
    }

    /// Finds what stops a message before the provider is asked.
    fn check(&self, api: &Api, delivery: &Delivery) -> Result<(), ProviderError> {
        if delivery.template.is_none() && !self.texts {
            return Err(ProviderError::rejected(format!("{} sends only templates", self.name)));
        }
        let needs_sender = if delivery.template.is_some() {
            self.templates_need_sender
        } else {
            self.needs_sender
        };
        if needs_sender && !delivery.voice && api.sender.is_empty() {
            return Err(ProviderError::rejected(format!(
                "{}_SENDER isn't set",
                self.name.to_uppercase()
            )));
        }

        Ok(())
    }
}

/// The result of a request with one message.
fn single(results: Results) -> Result<String, ProviderError> {
    results.and_then(|mut results| results.remove(0))
}

/// Finds the entry of an answer that is about a message. The only message of a request gets the first entry. It is null when
/// there is none.
fn entry_of<'a>(entries: &'a Value, deliveries: &[Delivery], about: impl Fn(&Value) -> bool) -> &'a Value {
    let mut list = entries.as_array().into_iter().flatten();
    let entry = if deliveries.len() == 1 {
        list.next()
    } else {
        list.find(|entry| about(entry))
    };

    entry.unwrap_or(&Value::Null)
}

/// Says whether a provider's way to write a number means the message's.
fn is_to(number: &Value, delivery: &Delivery) -> bool {
    scalar(number).ends_with(&delivery.to[1..])
}

/// The numbers of a request, with commas.
fn destinations(deliveries: &[Delivery]) -> String {
    let numbers: Vec<&str> = deliveries.iter().map(|delivery| delivery.to.as_str()).collect();

    numbers.join(",")
}

pub(crate) fn included(name: &str) -> Option<&'static Included> {
    PROVIDERS.iter().find(|provider| provider.name == name)
}

/// A template's values by their names.
fn named(delivery: &Delivery) -> BTreeMap<&str, &str> {
    let params = delivery.params.iter();

    params
        .map(|param| (param.name.as_str(), param.value.as_str()))
        .collect()
}
