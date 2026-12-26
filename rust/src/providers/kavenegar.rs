//! <https://kavenegar.com/rest.html>

use std::borrow::Cow;

use super::Included;
use crate::api::{Api, answered, read, scalar};
use crate::{Delivery, ProviderError};

pub const PROVIDER: Included = Included {
    needs_sender: false,
    positional: true,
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

/// A template's values, and how many spaces Kavenegar takes in each.
const TOKENS: [(&str, usize); 5] = [
    ("token", 0),
    ("token2", 0),
    ("token3", 0),
    ("token10", 5),
    ("token20", 8),
];

async fn send(api: &Api, delivery: &Delivery) -> Result<String, ProviderError> {
    let mut form = vec![("receptor", Cow::from(&delivery.to))];
    let path = if let Some(template) = &delivery.template {
        form.push(("template", template.into()));
        for (i, param) in delivery.params.iter().enumerate() {
            let own_name = TOKENS.into_iter().find(|(token, _)| *token == param.name);
            let Some((name, spaces)) = own_name.or_else(|| TOKENS[..3].get(i).copied()) else {
                return Err(ProviderError::Rejected(
                    "the template's values after the third need the names token10 and token20".into(),
                ));
            };
            form.push((name, value(&param.value, spaces).into()));
        }

        "verify/lookup.json"
    } else {
        form.extend([
            ("message", Cow::from(&delivery.text)),
            ("localid", delivery.id.to_string().into()),
        ]);
        if !api.sender.is_empty() {
            form.push(("sender", (&api.sender).into()));
        }

        "sms/send.json"
    };

    let answer = read(
        api.post("/{key}/{+path}")
            .url_parameters([("key", api.key.as_str()), ("path", path)])
            .form(form),
    )
    .await?;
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

    let entry = &answer.body["entries"][0];
    let id = scalar(&entry["messageid"]);
    if id.is_empty() {
        return Err(answer.unreadable());
    }
    let code = entry["status"].as_i64().unwrap_or_default();
    let reason = answered(&scalar(&entry["statustext"]), code);
    match code {
        6 | 11 | 13 | 100 => Err(ProviderError::Rejected(reason)),
        14 => Err(ProviderError::Refused(reason)),
        _ => Ok(id),
    }
}

/// Puts no-break spaces in a value with more spaces than Kavenegar takes. They look the same on a phone, and with normal
/// ones the message is sure to be refused.
fn value(value: &str, spaces: usize) -> String {
    let words: Vec<&str> = value.split_whitespace().collect();

    words.join(if words.len() > spaces + 1 { "\u{a0}" } else { " " })
}
