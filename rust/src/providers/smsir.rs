//! <https://sms.ir/rest-api/>

use serde_json::{Value, json};

use super::Included;
use crate::api::{Api, answered, number, read, scalar};
use crate::{Delivery, ProviderError};

pub const PROVIDER: Included = Included {
    numeric_sender: true,
    numeric_templates: true,
    ..Included::new("smsir", "https://api.sms.ir/v1", |api, delivery| {
        Box::pin(send(api, delivery))
    })
};

async fn send(api: &Api, delivery: &Delivery) -> Result<String, ProviderError> {
    let (path, body) = if let Some(template) = &delivery.template {
        let parameters: Vec<Value> = delivery
            .params
            .iter()
            .map(|param| json!({ "name": param.name, "value": param.value }))
            .collect();

        (
            "/send/verify",
            json!({ "mobile": delivery.to, "templateId": number(template), "parameters": parameters }),
        )
    } else {
        (
            "/send/bulk",
            json!({ "lineNumber": number(&api.sender), "messageText": delivery.text, "mobiles": [delivery.to] }),
        )
    };

    let answer = read(api.post(path).header("X-API-KEY", &api.key).json(body)).await?;
    let Some(code) = answer.body["status"].as_i64() else {
        return Err(answer.unreadable());
    };
    let reason = answered(&scalar(&answer.body["message"]), code);
    match code {
        1 => {}
        104 | 115 => return Err(ProviderError::Refused(reason)),
        0 | 500.. => return Err(ProviderError::Unknown(reason)),
        _ => return Err(ProviderError::Rejected(reason)),
    }

    let data = &answer.body["data"];
    if let Some(id) = data["messageids"].get(0) {
        // Each number has its own ID here, and these two say that it has none.
        return match scalar(id).as_str() {
            "0" => Err(ProviderError::Refused("the number is on the blacklist".into())),
            "" => Err(ProviderError::Rejected(
                "the number is wrong or the message is too long".into(),
            )),
            id => Ok(id.into()),
        };
    }

    match scalar(&data["messageid"]).as_str() {
        "" | "0" => Err(answer.unreadable()),
        id => Ok(id.into()),
    }
}
