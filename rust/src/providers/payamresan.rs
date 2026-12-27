//! <https://payam-resan.com/web-service/>

use std::slice;

use serde_json::{Value, json};

use super::{Included, Results, entry_of, single};
use crate::api::{Answer, Api, answered, number, scalar};
use crate::ask_provider::{Names, balance, messages, tehran};
use crate::{Balance, Delivery, DeliveryStatus, Failure, ProviderError, ReceivedMessage};

pub const PROVIDER: Included = Included {
    numeric_sender: true,
    positional: true,
    calls: true,
    calls_read_codes: true,
    confirm: Some(|api, delivery| Box::pin(find(api, delivery))),
    many: Some(|api, deliveries| Box::pin(texts(api, deliveries))),
    // The provider's examples give this limit for its version 3, and none for this one.
    at_once: 99,
    schedules: true,
    status: Some(|api, id| Box::pin(status(api, id))),
    credit: Some(|api, _| Box::pin(credit(api))),
    received: Some(|api, _| Box::pin(received(api))),
    ..Included::new("payamresan", "https://www.payam-resan.com/uapi/v4", |api, delivery| {
        Box::pin(send(api, delivery))
    })
};

async fn send(api: &Api, delivery: &Delivery) -> Result<String, ProviderError> {
    let deliveries = slice::from_ref(delivery);
    let answer = if let Some(template) = &delivery.template {
        let mut recipient = recipient(delivery);
        recipient["parameters"] = json!(delivery.values());

        api.json(
            "/SendTokenMulti",
            json!({ "apiKey": api.key, "templateKey": template, "recipients": [recipient] }),
        )
        .await?
    } else if delivery.voice {
        // https://github.com/Mojeshahr/go-sms-webservice has this one, and the page above doesn't.
        api.json(
            "/SendVoiceOtp",
            json!({
                "apiKey": api.key,
                "destination": destination(delivery),
                "userTraceId": delivery.id.to_string(),
                "code": delivery.text,
                "repeat": false,
            }),
        )
        .await?
    } else {
        return single(texts(api, deliveries).await);
    };

    single(results(&answer, deliveries))
}

async fn texts(api: &Api, deliveries: &[Delivery]) -> Results {
    let at = deliveries[0].at.map(|at| {
        let local = at.to_zoned_datetime(tehran());

        local.strftime("%Y-%m-%dT%H:%M:%S").to_string()
    });
    let recipients: Vec<Value> = deliveries.iter().map(recipient).collect();
    let body = json!({
        "apiKey": api.key,
        "sender": number(&api.sender),
        "text": deliveries[0].text,
        "recipients": recipients,
        "sendTime": at,
    });

    results(&api.json("/Send", body).await?, deliveries)
}

fn recipient(delivery: &Delivery) -> Value {
    json!({ "destination": destination(delivery), "userTraceId": delivery.id.to_string() })
}

fn destination(delivery: &Delivery) -> i64 {
    number(&format!("98{}", &delivery.to[1..]))
}

fn results(answer: &Answer, deliveries: &[Delivery]) -> Results {
    if answer.body["success"].as_bool() == Some(true) {
        let results = deliveries.iter().map(|delivery| {
            let trace_id = delivery.id.to_string();
            let message = entry_of(&answer.body["result"], deliveries, |message| {
                scalar(&message["usertraceid"]) == trace_id
            });

            match scalar(&message["id"]) {
                id if id.is_empty() => Err(answer.unreadable()),
                id => Ok(id),
            }
        });

        return Ok(results.collect());
    }
    let Some(code) = answer.body["errorcode"].as_i64() else {
        return Err(answer.unreadable());
    };
    let reason = answered(&scalar(&answer.body["error"]), code);
    Err(match code {
        13 => ProviderError::Refused(reason),
        0 | 100 => ProviderError::Unknown(reason),
        _ => ProviderError::Rejected(failure(code), reason),
    })
}

/// Asks whether the provider got a message.
async fn find(api: &Api, delivery: &Delivery) -> Result<String, ProviderError> {
    let body = json!({ "apiKey": api.key, "userTraceIds": [delivery.id.to_string()] });
    let answer = api
        .json("/StatusByUserTraceId", body)
        .await
        .map_err(ProviderError::repeated)?;
    let message = &answer.body["result"][0];
    let code = message["statuscode"]
        .as_i64()
        .filter(|_| answer.body["success"].as_bool() == Some(true));
    let id = scalar(&message["id"]);

    match code {
        Some(8) => Err(ProviderError::rejected("the provider didn't get the message")),
        Some(code @ (7 | 12)) => Err(ProviderError::Refused(answered(&scalar(&message["status"]), code))),
        None | Some(10) => Err(answer.unreadable().repeated()),
        Some(_) if id.is_empty() => Err(answer.unreadable().repeated()),
        Some(_) => Ok(id),
    }
}

async fn status(api: &Api, id: &str) -> Result<DeliveryStatus, ProviderError> {
    let answer = ask(api, "/StatusById", json!({ "apiKey": api.key, "ids": [id] })).await?;

    Ok(match answer.body["result"][0]["statuscode"].as_i64() {
        Some(0 | 2) => DeliveryStatus::Pending,
        Some(1 | 3) => DeliveryStatus::Sent,
        Some(4) => DeliveryStatus::Delivered,
        Some(5 | 9 | 11) => DeliveryStatus::Undelivered,
        Some(7 | 12 | 15 | 16) => DeliveryStatus::Blocked,
        Some(6 | 13 | 14 | 17) => DeliveryStatus::Failed,
        _ => DeliveryStatus::Unknown,
    })
}

async fn credit(api: &Api) -> Result<Balance, ProviderError> {
    let answer = ask(api, "/GetAccountInfo", json!({ "apiKey": api.key })).await?;

    balance(&answer, &answer.body["result"]["credit"], "rial")
}

async fn received(api: &Api) -> Result<Vec<ReceivedMessage>, ProviderError> {
    let answer = ask(api, "/GetInbox", json!({ "apiKey": api.key })).await?;
    let names = Names {
        id: "id",
        from: "from",
        to: "to",
        text: "text",
        at: "time",
    };

    Ok(messages(&answer.body["result"], &names))
}

/// Makes a request that sends nothing.
async fn ask(api: &Api, path: &str, body: Value) -> Result<Answer, ProviderError> {
    let answer = api.json(path, body).await?;
    if answer.body["success"] == true {
        return Ok(answer);
    }

    Err(match answer.body["errorcode"].as_i64() {
        Some(code) => ProviderError::Rejected(failure(code), answered(&scalar(&answer.body["error"]), code)),
        None => answer.unreadable(),
    })
}

/// The kind of failure that a code means.
fn failure(code: i64) -> Failure {
    match code {
        1 | 11 => Failure::InvalidKey,
        15..=18 | 20..=22 | 24 => Failure::RateLimited,
        19 => Failure::NoCredit,
        _ => Failure::Rejected,
    }
}
