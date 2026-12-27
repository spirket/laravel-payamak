//! <https://asanak.com/api-docs>

use std::slice;

use serde_json::{Value, json};

use super::{Included, Results, destinations, named, single};
use crate::api::{Api, answered, number, scalar};
use crate::ask_provider::balance;
use crate::{Balance, Delivery, Failure, ProviderError};

pub const PROVIDER: Included = Included {
    key: "PASSWORD",
    username: true,
    numeric_templates: true,
    calls: true,
    call_url: Some("https://callapi.asanak.com/v1"),
    calls_read_codes: true,
    many: Some(|api, deliveries| Box::pin(texts(api, deliveries))),
    // The documentation has no limit.
    at_once: 100,
    credit: Some(|api, _| Box::pin(credit(api))),
    ..Included::new("asanak", "https://sms.asanak.ir/webservice/v2rest", |api, delivery| {
        Box::pin(async move {
            if delivery.voice {
                call(api, delivery).await
            } else {
                send(api, delivery).await
            }
        })
    })
};

async fn call(api: &Api, delivery: &Delivery) -> Result<String, ProviderError> {
    let body = json!({
        "username": api.username,
        "password": api.key,
        "code": delivery.text,
        "destination": delivery.to,
    });
    let answer = api.json("/call/otp", body).await?;

    match scalar(&answer.body["call_id"]) {
        id if answer.body["success"] == true && !id.is_empty() => Ok(id),
        _ => Err(answer.unreadable()),
    }
}

async fn send(api: &Api, delivery: &Delivery) -> Result<String, ProviderError> {
    let deliveries = slice::from_ref(delivery);
    let Some(template) = &delivery.template else {
        return single(texts(api, deliveries).await);
    };
    let body = json!({
        "username": api.username,
        "password": api.key,
        "template_id": number(template),
        "destination": delivery.to,
        "parameters": named(delivery),
    });

    single(request(api, "/template", body, deliveries).await)
}

async fn texts(api: &Api, deliveries: &[Delivery]) -> Results {
    let body = json!({
        "username": api.username,
        "password": api.key,
        "source": api.sender,
        "destination": destinations(deliveries),
        "message": deliveries[0].text,
    });

    request(api, "/sendsms", body, deliveries).await
}

async fn request(api: &Api, path: &str, body: Value, deliveries: &[Delivery]) -> Results {
    let answer = api.json(path, body).await?;
    let meta = &answer.body["meta"];
    let Some(code) = meta["status"].as_i64() else {
        return Err(answer.unreadable());
    };
    let reason = answered(&scalar(&meta["message"]), code);
    match code {
        200 => {
            // The IDs are in the order of the numbers, so a list of another length can't be read.
            let ids = answer.body["data"].as_array().map(Vec::as_slice).unwrap_or_default();
            if ids.is_empty() || deliveries.len() > 1 && ids.len() != deliveries.len() {
                return Err(answer.unreadable());
            }
            let results = ids.iter().take(deliveries.len()).map(|id| match scalar(id) {
                id if id.is_empty() => Err(answer.unreadable()),
                id => Ok(id),
            });

            Ok(results.collect())
        }
        1010 => Err(ProviderError::Refused(reason)),
        429 | 1002 | 1005 | 1006 | 1008 | 1009 | 1013 | 1014 | 1015 => {
            Err(ProviderError::Rejected(failure(code), reason))
        }
        _ => Err(ProviderError::Unknown(reason)),
    }
}

async fn credit(api: &Api) -> Result<Balance, ProviderError> {
    let body = json!({ "username": api.username, "password": api.key });
    let answer = api.json("/getrialcredit", body).await?;
    let meta = &answer.body["meta"];
    match meta["status"].as_i64() {
        Some(200) => balance(&answer, &answer.body["data"]["credit"], "rial"),
        Some(code) => Err(ProviderError::Rejected(
            failure(code),
            answered(&scalar(&meta["message"]), code),
        )),
        None => Err(answer.unreadable()),
    }
}

/// The kind of failure that a code means.
fn failure(code: i64) -> Failure {
    match code {
        429 => Failure::RateLimited,
        1002 => Failure::InvalidKey,
        1006 => Failure::NoCredit,
        _ => Failure::Rejected,
    }
}
