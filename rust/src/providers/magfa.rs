//! <https://messaging.magfa.com/ui/?public/wiki/api/http_v2>

use std::slice;

use laravel::http::client::PendingRequest;
use serde_json::json;

use super::{Included, Results, entry_of, is_to, single};
use crate::api::{Answer, Api, answered, read, scalar};
use crate::ask_provider::{Names, balance, messages};
use crate::{Balance, Delivery, DeliveryStatus, Failure, ProviderError, ReceivedMessage};

pub const PROVIDER: Included = Included {
    key: "PASSWORD",
    username: true,
    templates: false,
    confirm: Some(|api, delivery| Box::pin(confirm(api, delivery))),
    many: Some(|api, deliveries| Box::pin(texts(api, deliveries))),
    at_once: 100,
    status: Some(|api, id| Box::pin(status(api, id))),
    credit: Some(|api, _| Box::pin(credit(api))),
    received: Some(|api, _| Box::pin(received(api))),
    ..Included::new("magfa", "https://sms.magfa.com/api/http/sms/v2", |api, delivery| {
        Box::pin(async move { single(texts(api, slice::from_ref(delivery)).await) })
    })
};

async fn texts(api: &Api, deliveries: &[Delivery]) -> Results {
    let numbers: Vec<&str> = deliveries.iter().map(|delivery| delivery.to.as_str()).collect();
    let ids: Vec<u64> = deliveries.iter().map(|delivery| delivery.id).collect();
    let request = api.post("/send").basic_auth(&api.username, &api.key).json(json!({
        "senders": [api.sender],
        "recipients": numbers,
        "messages": [deliveries[0].text],
        "uids": ids,
    }));
    let answer = read(request).await?;
    match answer.body["status"].as_i64() {
        Some(0) => {}
        Some(code) => return Err(mistake(code)),
        None => return Err(answer.unreadable()),
    }

    let results = deliveries.iter().map(|delivery| {
        let message = entry_of(&answer.body["messages"], deliveries, |message| {
            is_to(&message["recipient"], delivery)
        });
        let id = scalar(&message["id"]);

        match message["status"].as_i64() {
            Some(0) if !id.is_empty() => Ok(id),
            Some(code) => Err(mistake(code)),
            None => Err(answer.unreadable()),
        }
    });

    Ok(results.collect())
}

fn mistake(code: i64) -> ProviderError {
    let known = describe(code);
    let reason = answered(known.unwrap_or_default(), code);
    match code {
        1 | 27 => ProviderError::Refused(reason),
        15 => ProviderError::Unknown(reason),
        _ if known.is_none() => ProviderError::Unknown(reason),
        _ => ProviderError::Rejected(failure(code), reason),
    }
}

async fn confirm(api: &Api, delivery: &Delivery) -> Result<String, ProviderError> {
    let request = api
        .get(&format!("/mid/{}", delivery.id))
        .basic_auth(&api.username, &api.key);
    let answer = read(request).await?;
    let id = scalar(&answer.body["mid"]);
    if answer.body["status"] != 0 || id.is_empty() || id == "-1" {
        return Err(ProviderError::Unknown(String::new()));
    }

    Ok(id)
}

fn describe(code: i64) -> Option<&'static str> {
    Some(match code {
        1 => "the number is wrong",
        2 => "the sender line is wrong",
        8 => "messages can't be sent at this hour",
        13 => "the text is empty",
        14 => "the account doesn't have enough credit",
        15 => "the provider had an internal error",
        16 => "the account isn't active",
        17 => "the account's time is over",
        18 => "the username, the domain, or the password is wrong",
        20 => "the sender line belongs to someone else",
        23 => "the provider is busy",
        27 => "the number is on the operator's blacklist",
        28 => "the number's prefix is blocked",
        29 => "the server's IP address isn't allowed",
        30 => "the text is too long",
        31 => "the request can't be read",
        33 => "the receiver blocked the sender line",
        35 => "the text has a character that isn't allowed",
        _ => return None,
    })
}

async fn status(api: &Api, id: &str) -> Result<DeliveryStatus, ProviderError> {
    let answer = ask(api, api.get("/statuses/{id}").url_parameters([("id", id)])).await?;

    Ok(match answer.body["dlrs"][0]["status"].as_i64() {
        Some(0) => DeliveryStatus::Pending,
        Some(1) => DeliveryStatus::Delivered,
        Some(2) => DeliveryStatus::Undelivered,
        Some(8) => DeliveryStatus::Sent,
        Some(16) => DeliveryStatus::Failed,
        _ => DeliveryStatus::Unknown,
    })
}

async fn credit(api: &Api) -> Result<Balance, ProviderError> {
    let answer = ask(api, api.get("/balance")).await?;

    balance(&answer, &answer.body["balance"], "")
}

async fn received(api: &Api) -> Result<Vec<ReceivedMessage>, ProviderError> {
    let answer = ask(api, api.get("/messages/100")).await?;
    let names = Names {
        id: "",
        from: "sendernumber",
        to: "recipientnumber",
        text: "body",
        at: "date",
    };

    Ok(messages(&answer.body["messages"], &names))
}

/// Makes a request that sends nothing.
async fn ask(api: &Api, request: PendingRequest) -> Result<Answer, ProviderError> {
    let answer = read(request.basic_auth(&api.username, &api.key)).await?;
    match answer.body["status"].as_i64() {
        Some(0) => Ok(answer),
        Some(code) => Err(ProviderError::Rejected(
            failure(code),
            answered(describe(code).unwrap_or_default(), code),
        )),
        None => Err(answer.unreadable()),
    }
}

/// The kind of failure that a code means.
fn failure(code: i64) -> Failure {
    match code {
        14 => Failure::NoCredit,
        18 => Failure::InvalidKey,
        23 => Failure::Unreachable,
        _ => Failure::Rejected,
    }
}
