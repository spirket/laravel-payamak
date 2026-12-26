//! <https://asanak.com/api-docs>

use serde_json::json;

use super::{Included, named};
use crate::api::{Api, answered, number, scalar};
use crate::{Delivery, ProviderError};

pub const PROVIDER: Included = Included {
    key: "PASSWORD",
    username: true,
    numeric_templates: true,
    ..Included::new("asanak", "https://sms.asanak.ir/webservice/v2rest", |api, delivery| {
        Box::pin(send(api, delivery))
    })
};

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
