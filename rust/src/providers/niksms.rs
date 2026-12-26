//! <https://niksms.com/fa/api-sms>

use super::Included;
use crate::api::{Api, answered, read, scalar};
use crate::{Delivery, ProviderError};

pub const PROVIDER: Included = Included {
    key: "PASSWORD",
    username: true,
    templates: false,
    ..Included::new("niksms", "https://niksms.com/api/v2", |api, delivery| {
        Box::pin(send(api, delivery))
    })
};

async fn send(api: &Api, delivery: &Delivery) -> Result<String, ProviderError> {
    let id = delivery.id.to_string();
    let form = [
        ("username", api.username.as_str()),
        ("password", &api.key),
        ("message", &delivery.text),
        ("senderNumber", &api.sender),
        ("recipient", &delivery.to),
        ("localId", &id),
    ];
    let answer = read(api.post("/send/one").form(form)).await?;

    // The documentation doesn't say whether the answer is inside Data.
    let message = answer
        .body
        .get("data")
        .filter(|data| data.is_object())
        .unwrap_or(&answer.body);
    let Some(code) = message["status"].as_i64() else {
        return Err(answer.unreadable());
    };
    let known = describe(code);
    let reason = answered(known.unwrap_or(&scalar(&message["warningmessage"])), code);
    match code {
        1 | 13 => {
            let id = scalar(&message["nikid"]);

            Ok(if id.is_empty() { scalar(&message["id"]) } else { id })
        }
        11 => Err(ProviderError::Refused(reason)),
        2 => Err(ProviderError::Unknown(reason)),
        _ if known.is_none() => Err(ProviderError::Unknown(reason)),
        _ => Err(ProviderError::Rejected(reason)),
    }
}

fn describe(code: i64) -> Option<&'static str> {
    Some(match code {
        2 => "the provider had an unknown error",
        3 => "the account doesn't have enough credit",
        4 => "messages can't be sent at this hour",
        5 => "the text has a filtered word",
        7 => "the sender line isn't active",
        8 => "a value is missing or wrong",
        9 => "the text is empty",
        10 => "the sender line is wrong or belongs to someone else",
        11 => "the number is wrong",
        12 => "the kind of message is wrong",
        14 => "the account is blocked",
        15 => "the provider is updating its system",
        18 => "the account's time is over",
        19 => "the username or the password is wrong",
        _ => return None,
    })
}
