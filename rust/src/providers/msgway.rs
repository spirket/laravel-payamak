//! <https://msgway.com/doc>

use laravel::http::client::PendingRequest;
use serde_json::json;

use super::Included;
use crate::api::{Answer, Api, answered, number, read, scalar};
use crate::ask_provider::balance;
use crate::provider::http_failure_of;
use crate::{Balance, Delivery, DeliveryStatus, Failure, ProviderError};

pub const PROVIDER: Included = Included {
    texts: false,
    numeric_templates: true,
    positional: true,
    calls: true,
    calls_with_templates: true,
    status: Some(|api, id| Box::pin(status(api, id))),
    credit: Some(|api, _| Box::pin(credit(api))),
    ..Included::new("msgway", "https://api.msgway.com", |api, delivery| {
        Box::pin(send(api, delivery))
    })
};

async fn send(api: &Api, delivery: &Delivery) -> Result<String, ProviderError> {
    let mut body = json!({
        "mobile": format!("+98{}", &delivery.to[1..]),
        "method": if delivery.voice { "ivr" } else { "sms" },
        "templateID": number(delivery.template.as_deref().unwrap_or_default()),
    });
    // A login code has its own field. The other values go by their order.
    let mut params = Vec::new();
    for param in &delivery.params {
        if param.name == "code" {
            body["code"] = json!(param.value);
        } else {
            params.push(&param.value);
        }
    }
    if !params.is_empty() {
        body["params"] = json!(params);
    }

    let answer = read(api.post("/send").header("apiKey", &api.key).json(body)).await?;
    let id = scalar(&answer.body["referenceid"]);
    let error = &answer.body["error"];
    match answer.body["status"].as_str() {
        Some("success") if !id.is_empty() => Ok(id),
        Some("error") if error.is_object() => {
            let code = scalar(&error["code"]).parse().unwrap_or(answer.status.into());
            let reason = answered(&scalar(&error["message"]), code);

            Err(if answer.status < 500 {
                ProviderError::Rejected(failure(code, answer.status), reason)
            } else {
                ProviderError::Unknown(reason)
            })
        }
        _ => Err(answer.unreadable()),
    }
}

async fn status(api: &Api, id: &str) -> Result<DeliveryStatus, ProviderError> {
    let answer = ask(api, api.post("/status").json(json!({ "OTPReferenceID": id }))).await?;

    Ok(match answer.body["otpstatus"].as_str() {
        Some("pending") => DeliveryStatus::Pending,
        Some("sent" | "operatorDelivered") => DeliveryStatus::Sent,
        Some("delivered" | "seen") => DeliveryStatus::Delivered,
        Some("notDelivered") => DeliveryStatus::Undelivered,
        Some("failed") => DeliveryStatus::Failed,
        _ => DeliveryStatus::Unknown,
    })
}

async fn credit(api: &Api) -> Result<Balance, ProviderError> {
    let answer = ask(api, api.post("/balance/get")).await?;

    balance(&answer, &answer.body["data"]["balance"], "")
}

/// Makes a request that sends nothing.
async fn ask(api: &Api, request: PendingRequest) -> Result<Answer, ProviderError> {
    let answer = read(request.header("apiKey", &api.key)).await?;
    if answer.body["status"] == "success" {
        return Ok(answer);
    }
    let error = &answer.body["error"];
    if !error.is_object() {
        return Err(answer.unreadable());
    }
    let code = scalar(&error["code"]).parse().unwrap_or(answer.status.into());

    Err(ProviderError::Rejected(
        failure(code, answer.status),
        answered(&scalar(&error["message"]), code),
    ))
}

/// The kind of failure that a code means, or else the status.
fn failure(code: i64, status: u16) -> Failure {
    match code {
        12 => Failure::TemplateMissing,
        _ => http_failure_of(code, status),
    }
}
