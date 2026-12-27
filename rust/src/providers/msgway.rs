//! <https://msgway.com/doc>

use serde_json::json;

use super::Included;
use crate::api::{Api, answered, number, read, scalar};
use crate::{Delivery, ProviderError};

pub const PROVIDER: Included = Included {
    texts: false,
    numeric_templates: true,
    positional: true,
    calls: true,
    calls_with_templates: true,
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
                ProviderError::Rejected(reason)
            } else {
                ProviderError::Unknown(reason)
            })
        }
        _ => Err(answer.unreadable()),
    }
}
