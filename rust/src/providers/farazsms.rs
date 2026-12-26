//! <https://docs.farazsms.com/>

use serde_json::{Map, Value, json};

use super::Included;
use crate::api::{Api, answered, read, scalar};
use crate::provider::from_status;
use crate::{Delivery, ProviderError};

pub const PROVIDER: Included = Included {
    templates_need_sender: true,
    // The same Idempotency-Key gets the first answer again, not a new message.
    confirm: Some(|api, delivery| Box::pin(async move { send(api, delivery).await.map_err(ProviderError::repeated) })),
    ..Included::new("farazsms", "https://api.iranpayamak.com/ws/v1", |api, delivery| {
        Box::pin(send(api, delivery))
    })
};

async fn send(api: &Api, delivery: &Delivery) -> Result<String, ProviderError> {
    let (path, body) = if let Some(template) = &delivery.template {
        let attributes: Map<String, Value> = delivery
            .params
            .iter()
            .map(|param| (param.name.clone(), Value::from(param.value.as_str())))
            .collect();

        (
            "/sms/pattern",
            json!({
                "code": template,
                "attributes": attributes,
                "recipient": delivery.to,
                "line_number": api.sender,
                "number_format": "english",
            }),
        )
    } else {
        (
            "/sms/simple",
            json!({
                "text": delivery.text,
                "recipients": [delivery.to],
                "line_number": api.sender,
                "number_format": "english",
            }),
        )
    };

    let request = api
        .post(path)
        .header("Api-Key", &api.key)
        .header("Idempotency-Key", format!("payamak-{}", delivery.id))
        .json(body);
    let answer = read(request).await?;
    let state = answer.body["status"].as_str();
    if answer.status >= 300 || state == Some("error") {
        let message = scalar(&answer.body["message"]);
        let mut error = from_status(answer.status);
        if answer.status < 300 {
            error = ProviderError::Rejected("the provider refused the message".into());
        }
        if let (ProviderError::Rejected(reason) | ProviderError::Unknown(reason), false) =
            (&mut error, message.is_empty())
        {
            *reason = answered(&message, answer.status.into());
        }

        return Err(error);
    }

    let data = &answer.body["data"];
    let id = scalar(&data["id"]);
    if state != Some("success") || id.is_empty() {
        return Err(answer.unreadable());
    }

    match data["status"].as_str() {
        Some(state @ ("rejected" | "insufficient-balance" | "cancelled" | "canceled")) => {
            Err(ProviderError::Rejected(format!("the message's status is {state}")))
        }
        _ => Ok(id),
    }
}
