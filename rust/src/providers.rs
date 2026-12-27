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
use crate::config::is_number;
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
    /// Whether the provider makes voice calls. `send` gets them too.
    pub calls: bool,
    /// The address for calls, when it isn't `url`.
    pub call_url: Option<&'static str>,
    /// Whether a call can read a template.
    pub calls_with_templates: bool,
    /// Whether a call reads only a code, and no other text.
    pub calls_read_codes: bool,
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
            calls: false,
            call_url: None,
            calls_with_templates: false,
            calls_read_codes: false,
            send,
            confirm: None,
        }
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
        if delivery.template.is_none() && !self.texts {
            return Err(ProviderError::Rejected(format!("{} sends only templates", self.name)));
        }
        let needs_sender = if delivery.template.is_some() {
            self.templates_need_sender
        } else {
            self.needs_sender
        };
        if needs_sender && !delivery.voice && api.sender.is_empty() {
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
