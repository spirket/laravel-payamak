//! <https://sms.ir/rest-api/>

use laravel::http::client::PendingRequest;
use serde_json::{Value, json};

use super::Included;
use crate::api::{Answer, Api, answered, number, read, scalar};
use crate::ask_provider::{Names, balance, messages};
use crate::{Balance, Delivery, DeliveryStatus, ProviderError, ReceivedMessage};

pub const PROVIDER: Included = Included {
    numeric_sender: true,
    numeric_templates: true,
    schedules: true,
    status: Some(|api, id| Box::pin(status(api, id))),
    credit: Some(|api, _| Box::pin(credit(api))),
    received: Some(|api, _| Box::pin(received(api))),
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
        let mut body =
            json!({ "lineNumber": number(&api.sender), "messageText": delivery.text, "mobiles": [delivery.to] });
        if let Some(at) = delivery.at {
            body["sendDateTime"] = json!(at.as_second());
        }

        ("/send/bulk", body)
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
        Some(code) => Err(ProviderError::Rejected(answered(
            &scalar(&answer.body["message"]),
            code,
        ))),
        None => Err(answer.unreadable()),
    }
}
