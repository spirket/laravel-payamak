//! <https://kavenegar.com/rest.html>

use std::borrow::Cow;

use laravel::http::client::PendingRequest;

use super::Included;
use crate::api::{Answer, Api, answered, read, scalar};
use crate::{Delivery, ProviderError};

pub const PROVIDER: Included = Included {
    needs_sender: false,
    positional: true,
    calls: true,
    calls_with_templates: true,
    // Kavenegar doesn't send a localid twice. It returns the first message.
    confirm: Some(|api, delivery| {
        Box::pin(async move {
            if delivery.template.is_some() {
                return Err(ProviderError::Unknown(String::new()));
            }

            send(api, delivery).await.map_err(ProviderError::repeated)
        })
    }),
    ..Included::new("kavenegar", "https://api.kavenegar.com/v1", |api, delivery| {
        Box::pin(send(api, delivery))
    })
};

/// The names of a template's values, for Najva too.
const TOKENS: [&str; 5] = ["token", "token2", "token3", "token10", "token20"];

type Fields<'a> = Vec<(&'static str, Cow<'a, str>)>;

async fn send(api: &Api, delivery: &Delivery) -> Result<String, ProviderError> {
    let (path, form) = if delivery.template.is_some() {
        let mut form = template(delivery, [0, 0, 0, 5, 8])?;
        if delivery.voice {
            form.push(("type", "call".into()));
        }

        ("verify/lookup.json", form)
    } else {
        let mut form = vec![
            ("receptor", Cow::from(&delivery.to)),
            ("message", (&delivery.text).into()),
            ("localid", delivery.id.to_string().into()),
        ];
        if delivery.voice {
            ("call/maketts.json", form)
        } else {
            if !api.sender.is_empty() {
                form.push(("sender", (&api.sender).into()));
            }

            ("sms/send.json", form)
        }
    };

    result(&read(request(api, path).form(form)).await?)
}

/// The key is in the address, for Najva too.
pub(super) fn request(api: &Api, path: &str) -> PendingRequest {
    api.post("/{key}/{+path}")
        .url_parameters([("key", api.key.as_str()), ("path", path)])
}

/// A template's request. `spaces` says how many spaces the provider takes in each of [`TOKENS`].
pub(super) fn template(delivery: &Delivery, spaces: [usize; 5]) -> Result<Fields<'_>, ProviderError> {
    let template = delivery.template.as_deref().unwrap_or_default();
    let mut form = vec![("receptor", Cow::from(&delivery.to)), ("template", template.into())];
    for (i, param) in delivery.params.iter().enumerate() {
        let own = TOKENS.iter().position(|token| *token == param.name);
        let Some(i) = own.or((i < 3).then_some(i)) else {
            return Err(ProviderError::Rejected(
                "the template's values after the third need the names token10 and token20".into(),
            ));
        };
        form.push((TOKENS[i], value(&param.value, spaces[i]).into()));
    }

    Ok(form)
}

pub(super) fn result(answer: &Answer) -> Result<String, ProviderError> {
    let returned = &answer.body["return"];
    let Some(code) = returned["status"].as_i64() else {
        return Err(answer.unreadable());
    };
    let reason = answered(&scalar(&returned["message"]), code);
    match code {
        200 => {}
        411 => return Err(ProviderError::Refused(reason)),
        431 => {
            return Err(ProviderError::Rejected(answered(
                "a value of the template has a space, a line break, or an underscore. A value with spaces needs %token10 or %token20 in the template",
                code,
            )));
        }
        500.. => return Err(ProviderError::Unknown(reason)),
        _ => return Err(ProviderError::Rejected(reason)),
    }

    // A call's answer has one message without a list.
    let entries = &answer.body["entries"];
    let entry = entries.get(0).unwrap_or(entries);
    let id = scalar(&entry["messageid"]);
    if id.is_empty() {
        return Err(answer.unreadable());
    }
    let code = entry["status"].as_i64().unwrap_or_default();
    let reason = answered(&scalar(&entry["statustext"]), code);
    if id == "0" {
        return Err(ProviderError::Refused(reason));
    }
    match code {
        6 | 11 | 13 | 100 => Err(ProviderError::Rejected(reason)),
        14 => Err(ProviderError::Refused(reason)),
        _ => Ok(id),
    }
}

/// Puts no-break spaces in a value with more spaces than the provider takes. They look the same on a phone, and with normal
/// ones the message is sure to be refused.
fn value(value: &str, spaces: usize) -> String {
    let words: Vec<&str> = value.split_whitespace().collect();

    words.join(if words.len() > spaces + 1 { "\u{a0}" } else { " " })
}
