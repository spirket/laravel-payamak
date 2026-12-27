//! <https://raygansms.com/Upload/RestFulSmsWebservice.pdf>

use serde_json::{Value, json};

use super::Included;
use crate::api::{Answer, Api, answered, read, scalar};
use crate::ask_provider::balance;
use crate::{Balance, Delivery, DeliveryStatus, Failure, ProviderError};

pub const PROVIDER: Included = Included {
    key: "PASSWORD",
    username: true,
    templates: false,
    schedules: true,
    status: Some(|api, id| Box::pin(status(api, id))),
    credit: Some(|api, _| Box::pin(credit(api))),
    ..Included::new("raygansms", "https://www.raygansms.com/api/smsAPI", |api, delivery| {
        Box::pin(send(api, delivery))
    })
};

async fn send(api: &Api, delivery: &Delivery) -> Result<String, ProviderError> {
    let request = api
        .post("/SendMessage")
        .basic_auth(&api.username, &api.key)
        .json(json!({
            "PhoneNumber": api.sender,
            "Message": delivery.text,
            "Mobiles": [delivery.to],
            "UserGroupID": delivery.id.to_string(),
            // A time in the past sends the message now.
            "SendDateInTimeStamp": delivery.at.map_or(0, |at| at.as_second()),
        }));
    let answer = read(request).await?;
    let Some(code) = answer.body["code"].as_i64() else {
        return Err(answer.unreadable());
    };
    let id = scalar(&answer.body["result"]);
    let reason = answered(&scalar(&answer.body["message"]), code);
    match code {
        0 if !id.is_empty() => Ok(id),
        1001..=2009 | 3003 | 3004 => Err(ProviderError::Rejected(failure(code), reason)),
        _ => Err(ProviderError::Unknown(reason)),
    }
}

async fn status(api: &Api, id: &str) -> Result<DeliveryStatus, ProviderError> {
    let answer = ask(api, "/GroupMessageStatus", json!({ "GroupMessageId": id })).await?;
    let group = &answer.body["result"][0];
    match group["statuscode"].as_i64() {
        Some(2) => return Ok(DeliveryStatus::Pending),
        Some(3) => return Ok(DeliveryStatus::Failed),
        _ => {}
    }

    Ok(match scalar(&group["receivedmsgs"][0]["status"]).as_str() {
        "x" => DeliveryStatus::Pending,
        "1" => DeliveryStatus::Delivered,
        "2" => DeliveryStatus::Undelivered,
        "8" => DeliveryStatus::Sent,
        "16" | "23" | "27" => DeliveryStatus::Failed,
        _ => DeliveryStatus::Unknown,
    })
}

async fn credit(api: &Api) -> Result<Balance, ProviderError> {
    let answer = ask(api, "/GetCredit", json!({})).await?;

    balance(&answer, &answer.body["result"], "")
}

/// Makes a request that sends nothing.
async fn ask(api: &Api, path: &str, body: Value) -> Result<Answer, ProviderError> {
    let answer = read(api.post(path).basic_auth(&api.username, &api.key).json(body)).await?;
    match answer.body["code"].as_i64() {
        Some(0) => Ok(answer),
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
        3003 => Failure::NoCredit,
        _ => Failure::Rejected,
    }
}
