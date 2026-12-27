//! <https://asanak.com/api-docs>

use serde_json::json;

use super::{Included, named};
use crate::api::{Api, answered, number, scalar};
use crate::ask_provider::balance;
use crate::{Balance, Delivery, ProviderError};

pub const PROVIDER: Included = Included {
    key: "PASSWORD",
    username: true,
    numeric_templates: true,
    calls: true,
    call_url: Some("https://callapi.asanak.com/v1"),
    calls_read_codes: true,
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
    let (path, body) = if let Some(template) = &delivery.template {
        (
            "/template",
            json!({
                "username": api.username,
                "password": api.key,
                "template_id": number(template),
                "destination": delivery.to,
                "parameters": named(delivery),
            }),
        )
    } else {
        (
            "/sendsms",
            json!({
                "username": api.username,
                "password": api.key,
                "source": api.sender,
                "destination": delivery.to,
                "message": delivery.text,
            }),
        )
    };

    let answer = api.json(path, body).await?;
    let meta = &answer.body["meta"];
    let Some(code) = meta["status"].as_i64() else {
        return Err(answer.unreadable());
    };
    let reason = answered(&scalar(&meta["message"]), code);
    match code {
        200 => match scalar(&answer.body["data"][0]) {
            id if id.is_empty() => Err(answer.unreadable()),
            id => Ok(id),
        },
        1010 => Err(ProviderError::Refused(reason)),
        429 | 1002 | 1005 | 1006 | 1008 | 1009 | 1013 | 1014 | 1015 => Err(ProviderError::Rejected(reason)),
        _ => Err(ProviderError::Unknown(reason)),
    }
}

async fn credit(api: &Api) -> Result<Balance, ProviderError> {
    let body = json!({ "username": api.username, "password": api.key });
    let answer = api.json("/getrialcredit", body).await?;
    let meta = &answer.body["meta"];
    match meta["status"].as_i64() {
        Some(200) => balance(&answer, &answer.body["data"]["credit"], "rial"),
        Some(code) => Err(ProviderError::Rejected(answered(&scalar(&meta["message"]), code))),
        None => Err(answer.unreadable()),
    }
}
