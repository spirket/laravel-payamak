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

use crate::api::Api;
use crate::provider::Sending;
use crate::{Delivery, ProviderError};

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
    pub send: Call,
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
            send,
            confirm: None,
        }
    }

    /// Sends a message. When the answer is missing, it asks the provider what became of the message.
    pub(crate) async fn send(&self, api: &Api, delivery: &Delivery) -> Result<String, ProviderError> {
        if delivery.template.is_none() && !self.texts {
            return Err(ProviderError::Rejected(format!("{} sends only templates", self.name)));
        }
        let needs_sender = if delivery.template.is_some() {
            self.templates_need_sender
        } else {
            self.needs_sender
        };
        if needs_sender && api.sender.is_empty() {
            return Err(ProviderError::Rejected(format!(
                "{}_SENDER isn't set",
                self.name.to_uppercase()
            )));
        }

        let result = (self.send)(api, delivery).await;
        let (Err(ProviderError::Unknown(_)), Some(confirm)) = (&result, self.confirm) else {
            return result;
        };

        match confirm(api, delivery).await {
            Err(ProviderError::Unknown(_)) => result,
            confirmed => confirmed,
        }
    }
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
