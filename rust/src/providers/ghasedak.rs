//! <https://ghasedak.me/docs>

use serde_json::{Value, json};

use super::Included;
use crate::api::{Api, answered, read, scalar};
use crate::{Delivery, ProviderError};

pub const PROVIDER: Included = Included {
    needs_sender: false,
    confirm: Some(|api, delivery| Box::pin(confirm(api, delivery))),
    ..Included::new(
        "ghasedak",
        "https://gateway.ghasedak.me/rest/api/v1/WebService",
        |api, delivery| Box::pin(send(api, delivery)),
    )
};

async fn send(api: &Api, delivery: &Delivery) -> Result<String, ProviderError> {
    let id = delivery.id.to_string();
    let (path, body) = if let Some(template) = &delivery.template {
        let inputs: Vec<Value> = delivery
            .params
            .iter()
            .map(|param| json!({ "param": param.name, "value": param.value }))
            .collect();

        (
            "/SendOtpSMS",
            json!({
                "receptors": [{ "mobile": delivery.to, "clientReferenceId": id }],
                "templateName": template,
                "inputs": inputs,
            }),
        )
    } else {
        let mut body = json!({ "message": delivery.text, "receptor": delivery.to, "clientReferenceId": id });
        if !api.sender.is_empty() {
            body["lineNumber"] = json!(api.sender);
        }

        ("/SendSingleSMS", body)
    };

    let answer = read(api.post(path).header("ApiKey", &api.key).json(body)).await?;
    let Some(code) = answer.body["statuscode"].as_i64() else {
        return Err(answer.unreadable());
    };
    let data = &answer.body["data"];
    let id = scalar(&data["items"].get(0).unwrap_or(data)["messageid"]);
    let reason = answered(&scalar(&answer.body["message"]), code);
    match code {
        200 if answer.body["issuccess"] == true && !id.is_empty() => Ok(id),
        400..=450 => Err(ProviderError::Rejected(reason)),
        _ => Err(ProviderError::Unknown(reason)),
    }
}

async fn confirm(api: &Api, delivery: &Delivery) -> Result<String, ProviderError> {
    let request = api
        .get("/CheckSmsStatus")
        .query([("Ids", delivery.id.to_string().as_str()), ("Type", "2")])
        .header("ApiKey", &api.key);
    let answer = read(request).await?;
    let message = &answer.body["data"][0];
    match message["status"].as_i64() {
        Some(1) => Err(ProviderError::Rejected("the message was canceled".into())),
        Some(2) => Err(ProviderError::Refused("the number is on the blacklist".into())),
        Some(3..=5) => Ok(scalar(&message["messageid"])),
        _ => Err(ProviderError::Unknown(String::new())),
    }
}
