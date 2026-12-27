//! <https://kavenegar.com/rest.html>

use std::borrow::Cow;
use std::slice;

use laravel::http::client::PendingRequest;
use serde_json::Value;

use super::{Included, Results, destinations, entry_of, is_to, single};
use crate::api::{Answer, Api, answered, read, scalar};
use crate::ask_provider::{Names, balance, messages};
use crate::{Balance, Delivery, DeliveryStatus, Failure, ProviderError, ReceivedMessage};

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
    many: Some(|api, deliveries| Box::pin(texts(api, deliveries))),
    at_once: 200,
    schedules: true,
    status: Some(|api, id| Box::pin(status(api, id))),
    credit: Some(|api, _| Box::pin(credit(api))),
    received: Some(|api, _| Box::pin(received(api))),
    ..Included::new("kavenegar", "https://api.kavenegar.com/v1", |api, delivery| {
        Box::pin(send(api, delivery))
    })
};

/// The names of a template's values, for Najva too.
const TOKENS: [&str; 5] = ["token", "token2", "token3", "token10", "token20"];

type Fields<'a> = Vec<(&'static str, Cow<'a, str>)>;

async fn send(api: &Api, delivery: &Delivery) -> Result<String, ProviderError> {
    if delivery.template.is_none() && !delivery.voice {
        return single(texts(api, slice::from_ref(delivery)).await);
    }
    let (path, form) = if delivery.template.is_some() {
        let mut form = template(delivery, [0, 0, 0, 5, 8])?;
        if delivery.voice {
            form.push(("type", "call".into()));
        }

        ("verify/lookup.json", form)
    } else {
        let form = vec![
            ("receptor", Cow::from(&delivery.to)),
            ("message", (&delivery.text).into()),
            ("localid", delivery.id.to_string().into()),
        ];

        ("call/maketts.json", form)
    };

    single(results(
        &read(request(api, path).form(form)).await?,
        slice::from_ref(delivery),
    ))
}

async fn texts(api: &Api, deliveries: &[Delivery]) -> Results {
    let ids: Vec<String> = deliveries.iter().map(|delivery| delivery.id.to_string()).collect();
    let mut form = vec![
        ("receptor", Cow::from(destinations(deliveries))),
        ("message", (&deliveries[0].text).into()),
        ("localid", ids.join(",").into()),
    ];
    if !api.sender.is_empty() {
        form.push(("sender", (&api.sender).into()));
    }
    if let Some(at) = deliveries[0].at {
        form.push(("date", at.as_second().to_string().into()));
    }

    results(&read(request(api, "sms/send.json").form(form)).await?, deliveries)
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
            return Err(ProviderError::rejected(
                "the template's values after the third need the names token10 and token20",
            ));
        };
        form.push((TOKENS[i], value(&param.value, spaces[i]).into()));
    }

    Ok(form)
}

/// Reads what became of each message, for Najva too.
pub(super) fn results(answer: &Answer, deliveries: &[Delivery]) -> Results {
    let returned = &answer.body["return"];
    let Some(code) = returned["status"].as_i64() else {
        return Err(answer.unreadable());
    };
    let reason = answered(&scalar(&returned["message"]), code);
    match code {
        200 => {}
        411 => return Err(ProviderError::Refused(reason)),
        431 => {
            return Err(ProviderError::rejected(answered(
                "a value of the template has a space, a line break, or an underscore. A value with spaces needs %token10 or %token20 in the template",
                code,
            )));
        }
        500.. => return Err(ProviderError::Unknown(reason)),
        _ => return Err(ProviderError::Rejected(failure(code), reason)),
    }

    let entries = &answer.body["entries"];
    if entries.is_object() {
        // A call's answer has one message without a list.
        return Ok(vec![result(answer, entries)]);
    }
    let results = deliveries.iter().map(|delivery| {
        let entry = entry_of(entries, deliveries, |entry| is_to(&entry["receptor"], delivery));

        result(answer, entry)
    });

    Ok(results.collect())
}

fn result(answer: &Answer, entry: &Value) -> Result<String, ProviderError> {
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
        6 | 11 | 13 | 100 => Err(ProviderError::rejected(reason)),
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

async fn status(api: &Api, id: &str) -> Result<DeliveryStatus, ProviderError> {
    let answer = ask(request(api, "sms/status.json").form([("messageid", id)])).await?;

    Ok(delivery_status(&answer))
}

async fn credit(api: &Api) -> Result<Balance, ProviderError> {
    let answer = ask(request(api, "account/info.json")).await?;

    balance(&answer, &answer.body["entries"]["remaincredit"], "rial")
}

async fn received(api: &Api) -> Result<Vec<ReceivedMessage>, ProviderError> {
    if api.sender.is_empty() {
        return Err(ProviderError::rejected("KAVENEGAR_SENDER isn't set"));
    }
    let form = [("linenumber", api.sender.as_str()), ("isread", "0")];
    let answer = ask(request(api, "sms/receive.json").form(form)).await?;

    Ok(inbox(&answer))
}

/// Reads a message's status, for Najva too.
pub(super) fn delivery_status(answer: &Answer) -> DeliveryStatus {
    match answer.body["entries"][0]["status"].as_i64() {
        Some(1 | 2) => DeliveryStatus::Pending,
        Some(4 | 5) => DeliveryStatus::Sent,
        Some(10) => DeliveryStatus::Delivered,
        Some(11) => DeliveryStatus::Undelivered,
        Some(14) => DeliveryStatus::Blocked,
        Some(6 | 13) => DeliveryStatus::Failed,
        _ => DeliveryStatus::Unknown,
    }
}

/// Reads the received messages, for Najva too.
pub(super) fn inbox(answer: &Answer) -> Vec<ReceivedMessage> {
    let names = Names {
        id: "messageid",
        from: "sender",
        to: "receptor",
        text: "message",
        at: "date",
    };

    messages(&answer.body["entries"], &names)
}

/// Makes a request that sends nothing, for Najva too.
pub(super) async fn ask(request: PendingRequest) -> Result<Answer, ProviderError> {
    let answer = read(request).await?;
    let returned = &answer.body["return"];
    match returned["status"].as_i64() {
        Some(200) => Ok(answer),
        Some(code) => Err(ProviderError::Rejected(
            failure(code),
            answered(&scalar(&returned["message"]), code),
        )),
        None => Err(answer.unreadable()),
    }
}

/// The kind of failure that a code means, for Najva too.
fn failure(code: i64) -> Failure {
    match code {
        403 => Failure::InvalidKey,
        409 => Failure::Unreachable,
        418 => Failure::NoCredit,
        424 => Failure::TemplateMissing,
        429 | 451 => Failure::RateLimited,
        _ => Failure::Rejected,
    }
}
