//! <https://sms.ir/rest-api/>

use std::slice;

use laravel::http::client::PendingRequest;
use serde_json::{Value, json};

use super::{Included, Results, single};
use crate::api::{Answer, Api, answered, number, read, scalar};
use crate::ask_provider::{Names, balance, messages};
use crate::{Balance, Delivery, DeliveryStatus, Failure, ProviderError, ReceivedMessage};

pub const PROVIDER: Included = Included {
    numeric_sender: true,
    numeric_templates: true,
    many: Some(|api, deliveries| Box::pin(texts(api, deliveries))),
    at_once: 100,
    schedules: true,
    status: Some(|api, id| Box::pin(status(api, id))),
    credit: Some(|api, _| Box::pin(credit(api))),
    received: Some(|api, _| Box::pin(received(api))),
    ..Included::new("smsir", "https://api.sms.ir/v1", |api, delivery| {
        Box::pin(send(api, delivery))
    })
};

async fn send(api: &Api, delivery: &Delivery) -> Result<String, ProviderError> {
    let deliveries = slice::from_ref(delivery);
    let Some(template) = &delivery.template else {
        return single(texts(api, deliveries).await);
    };
    let parameters: Vec<Value> = delivery
        .params
        .iter()
        .map(|param| json!({ "name": param.name, "value": param.value }))
        .collect();
    let body = json!({ "mobile": delivery.to, "templateId": number(template), "parameters": parameters });

    single(request(api, "/send/verify", body, deliveries).await)
}

async fn texts(api: &Api, deliveries: &[Delivery]) -> Results {
    let numbers: Vec<&str> = deliveries.iter().map(|delivery| delivery.to.as_str()).collect();
    let text = &deliveries[0].text;
    let mut body = json!({ "lineNumber": number(&api.sender), "messageText": text, "mobiles": numbers });
    if let Some(at) = deliveries[0].at {
        body["sendDateTime"] = json!(at.as_second());
    }

    request(api, "/send/bulk", body, deliveries).await
}

async fn request(api: &Api, path: &str, body: Value, deliveries: &[Delivery]) -> Results {
    let answer = read(api.post(path).header("X-API-KEY", &api.key).json(body)).await?;
    let Some(code) = answer.body["status"].as_i64() else {
        return Err(answer.unreadable());
    };
    let reason = answered(&scalar(&answer.body["message"]), code);
    match code {
        1 => {}
        104 | 115 => return Err(ProviderError::Refused(reason)),
        0 | 500.. => return Err(ProviderError::Unknown(reason)),
        _ => return Err(ProviderError::Rejected(failure(code), reason)),
    }

    let data = &answer.body["data"];
    let ids = data["messageids"].as_array().map(Vec::as_slice).unwrap_or_default();
    if ids.is_empty() {
        return match scalar(&data["messageid"]).as_str() {
            "" | "0" => Err(answer.unreadable()),
            id => Ok(vec![Ok(id.into()); deliveries.len()]),
        };
    }
    // The IDs are in the order of the numbers, so a list of another length can't be read.
    if deliveries.len() > 1 && ids.len() != deliveries.len() {
        return Err(answer.unreadable());
    }

    let results = ids.iter().take(deliveries.len()).map(|id| match scalar(id).as_str() {
        "0" => Err(ProviderError::Refused("the number is on the blacklist".into())),
        "" => Err(ProviderError::rejected(
            "the number is wrong or the message is too long",
        )),
        id => Ok(id.into()),
    });

    Ok(results.collect())
}

async fn status(api: &Api, id: &str) -> Result<DeliveryStatus, ProviderError> {
    let answer = ask(api, api.get("/send/{id}").url_parameters([("id", id)])).await?;
    let state = &answer.body["data"]["deliverystate"];
    if state.is_null() {
        return Ok(DeliveryStatus::Pending);
    }

    Ok(match state.as_i64() {
        Some(1) => DeliveryStatus::Delivered,
        Some(2) => DeliveryStatus::Undelivered,
        Some(3 | 5) => DeliveryStatus::Sent,
        Some(4 | 6) => DeliveryStatus::Failed,
        Some(7) => DeliveryStatus::Blocked,
        _ => DeliveryStatus::Unknown,
    })
}

async fn credit(api: &Api) -> Result<Balance, ProviderError> {
    let answer = ask(api, api.get("/credit")).await?;

    balance(&answer, &answer.body["data"], "")
}

async fn received(api: &Api) -> Result<Vec<ReceivedMessage>, ProviderError> {
    let answer = ask(api, api.get("/receive/latest").query([("count", "100")])).await?;
    let names = Names {
        id: "",
        from: "mobile",
        to: "number",
        text: "messagetext",
        at: "receiveddatetime",
    };

    Ok(messages(&answer.body["data"], &names))
}

/// Makes a request that sends nothing.
async fn ask(api: &Api, request: PendingRequest) -> Result<Answer, ProviderError> {
    let answer = read(request.header("X-API-KEY", &api.key)).await?;
    match answer.body["status"].as_i64() {
        Some(1) => Ok(answer),
        Some(code) => Err(ProviderError::Rejected(
            failure(code),
            answered(&scalar(&answer.body["message"]), code),
        )),
        None => Err(answer.unreadable()),
    }
}

/// The kind of failure that a code means.
fn failure(code: i64) -> Failure {
    match code {
        10 | 11 => Failure::InvalidKey,
        20 => Failure::RateLimited,
        102 => Failure::NoCredit,
        113 => Failure::TemplateMissing,
        _ => Failure::Rejected,
    }
}
