//! <https://niksms.com/fa/api-sms>

use serde_json::Value;

use super::Included;
use crate::api::{Answer, Api, answered, read, scalar};
use crate::ask_provider::balance;
use crate::{Balance, Delivery, DeliveryStatus, Failure, ProviderError};

pub const PROVIDER: Included = Included {
    key: "PASSWORD",
    username: true,
    templates: false,
    status: Some(|api, id| Box::pin(status(api, id))),
    credit: Some(|api, _| Box::pin(credit(api))),
    ..Included::new("niksms", "https://niksms.com", |api, delivery| {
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
    let answer = read(api.post("/api/v2/send/one").form(form)).await?;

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
        _ => Err(ProviderError::Rejected(failure(code), reason)),
    }
}

async fn status(api: &Api, id: &str) -> Result<DeliveryStatus, ProviderError> {
    let form = [
        ("username", api.username.as_str()),
        ("password", &api.key),
        ("nikIds", id),
    ];
    let answer = read(api.post("/fa/publicapi/GetSmsDelivery").form(form)).await?;
    if !answer.body.is_array() {
        return Err(answer.unreadable());
    }

    // The documentation doesn't show this answer. Its codes are from https://github.com/sahand12/base-app.
    Ok(match scalar(&answer.body[0]).as_str() {
        "1" | "2" | "15" | "16" | "22" => DeliveryStatus::Pending,
        "3" | "18" => DeliveryStatus::Sent,
        "21" | "23" | "24" | "25" => DeliveryStatus::Undelivered,
        "9" | "10" => DeliveryStatus::Blocked,
        "4" | "6" | "8" | "11" | "14" | "17" | "19" | "20" => DeliveryStatus::Failed,
        _ => DeliveryStatus::Unknown,
    })
}

async fn credit(api: &Api) -> Result<Balance, ProviderError> {
    let form = [("username", api.username.as_str()), ("password", &api.key)];
    let response = api.post("/fa/publicapi/GetCredit").form(form).send().await?;
    // The answer is only a number.
    let answer = Answer {
        status: response.status().as_u16(),
        body: serde_json::from_slice(response.bytes()).unwrap_or(Value::Null),
    };

    balance(&answer, &answer.body, "rial")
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

/// The kind of failure that a code means.
fn failure(code: i64) -> Failure {
    match code {
        3 => Failure::NoCredit,
        15 => Failure::Unreachable,
        19 => Failure::InvalidKey,
        _ => Failure::Rejected,
    }
}
