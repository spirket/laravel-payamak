//! <https://ghasedak.me/docs>

use laravel::http::client::PendingRequest;
use serde_json::{Value, json};

use super::Included;
use crate::api::{Answer, Api, answered, read, scalar};
use crate::ask_provider::{Names, balance, messages};
use crate::provider::http_failure;
use crate::{Balance, Delivery, DeliveryStatus, Failure, ProviderError, ReceivedMessage};

pub const PROVIDER: Included = Included {
    needs_sender: false,
    calls: true,
    calls_with_templates: true,
    confirm: Some(|api, delivery| Box::pin(confirm(api, delivery))),
    schedules: true,
    status: Some(|api, id| Box::pin(status(api, id))),
    credit: Some(|api, _| Box::pin(credit(api))),
    received: Some(|api, _| Box::pin(received(api))),
    ..Included::new(
        "ghasedak",
        "https://gateway.ghasedak.me/rest/api/v1/WebService",
        |api, delivery| Box::pin(send(api, delivery)),
    )
};

async fn send(api: &Api, delivery: &Delivery) -> Result<String, ProviderError> {
    let id = delivery.id.to_string();
    let (path, body) = if delivery.voice {
        call(api, delivery)?
    } else if let Some(template) = &delivery.template {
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
        if let Some(at) = delivery.at {
            body["sendDate"] = json!(at.strftime("%Y-%m-%dT%H:%M:%SZ").to_string());
        }

        ("/SendSingleSMS", body)
    };

    let answer = read(api.post(path).header("ApiKey", &api.key).json(body)).await?;
    let Some(code) = answer.body["statuscode"].as_i64() else {
        return Err(answer.unreadable());
    };
    let data = &answer.body["data"];
    let first = data["items"].get(0).or_else(|| data["receptors"].get(0));
    let id = scalar(&first.unwrap_or(data)["messageid"]);
    let reason = answered(&scalar(&answer.body["message"]), code);
    match code {
        200 if answer.body["issuccess"] == true && !id.is_empty() => Ok(id),
        400..=450 => Err(ProviderError::Rejected(failure(code), reason)),
        _ => Err(ProviderError::Unknown(reason)),
    }
}

/// The request of a voice call.
fn call(api: &Api, delivery: &Delivery) -> Result<(&'static str, Value), ProviderError> {
    let id = delivery.id.to_string();
    let Some(template) = &delivery.template else {
        let mut body =
            json!({ "message": delivery.text, "receptors": [delivery.to], "clientReferenceId": id, "isVoice": true });
        if !api.sender.is_empty() {
            body["lineNumber"] = json!(api.sender);
        }

        return Ok(("/SendBulkSMS", body));
    };

    let mut body = json!({
        "receptors": [{ "mobile": delivery.to, "clientReferenceId": id }],
        "templateName": template,
        "isVoice": true,
    });
    for param in &delivery.params {
        let number = param.name.strip_prefix("param").and_then(|number| number.parse().ok());
        let name = match number {
            Some(1..=10) => param.name.as_str(),
            _ if delivery.params.len() == 1 => "param1",
            _ => {
                return Err(ProviderError::rejected(
                    "the values of a template in a call need the names param1 to param10",
                ));
            }
        };
        body[name] = json!(param.value);
    }

    Ok(("/SendOtpWithParams", body))
}

async fn confirm(api: &Api, delivery: &Delivery) -> Result<String, ProviderError> {
    let request = api
        .get("/CheckSmsStatus")
        .query([("Ids", delivery.id.to_string().as_str()), ("Type", "2")])
        .header("ApiKey", &api.key);
    let answer = read(request).await?;
    let message = &answer.body["data"][0];
    match message["status"].as_i64() {
        Some(1) => Err(ProviderError::rejected("the message was canceled")),
        Some(2) => Err(ProviderError::Refused("the number is on the blacklist".into())),
        Some(3..=5) => Ok(scalar(&message["messageid"])),
        _ => Err(ProviderError::Unknown(String::new())),
    }
}

async fn status(api: &Api, id: &str) -> Result<DeliveryStatus, ProviderError> {
    let answer = ask(api, api.get("/CheckSmsStatus").query([("Ids", id), ("Type", "1")])).await?;

    Ok(match answer.body["data"][0]["status"].as_i64() {
        Some(1) => DeliveryStatus::Failed,
        Some(2) => DeliveryStatus::Blocked,
        Some(3) => DeliveryStatus::Sent,
        Some(4) => DeliveryStatus::Undelivered,
        Some(5) => DeliveryStatus::Delivered,
        _ => DeliveryStatus::Unknown,
    })
}

async fn credit(api: &Api) -> Result<Balance, ProviderError> {
    let answer = ask(api, api.get("/GetAccountInformation")).await?;

    balance(&answer, &answer.body["data"]["credit"], "rial")
}

async fn received(api: &Api) -> Result<Vec<ReceivedMessage>, ProviderError> {
    if api.sender.is_empty() {
        return Err(ProviderError::rejected("GHASEDAK_SENDER isn't set"));
    }
    let answer = ask(
        api,
        api.get("/GetReceivedSmses")
            .query([("LineNumber", api.sender.as_str()), ("IsRead", "false")]),
    )
    .await?;
    let names = Names {
        id: "id",
        from: "sender",
        to: "linenumber",
        text: "message",
        at: "receivedate",
    };

    Ok(messages(&answer.body["data"]["items"], &names))
}

/// Makes a request that sends nothing.
async fn ask(api: &Api, request: PendingRequest) -> Result<Answer, ProviderError> {
    let answer = read(request.header("ApiKey", &api.key)).await?;
    match answer.body["issuccess"].as_bool() {
        Some(true) => Ok(answer),
        Some(false) => {
            let code = answer.body["statuscode"].as_i64().unwrap_or(answer.status.into());

            Err(ProviderError::Rejected(
                failure(code),
                answered(&scalar(&answer.body["message"]), code),
            ))
        }
        None => Err(answer.unreadable()),
    }
}

/// The kind of failure that a code means. The codes are HTTP's, and one of their own.
fn failure(code: i64) -> Failure {
    match code {
        418 => Failure::NoCredit,
        _ => http_failure(code),
    }
}
