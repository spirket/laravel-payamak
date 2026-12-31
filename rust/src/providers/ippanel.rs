//! <https://ippanelcom.github.io/Edge-Document/>

use laravel::http::client::PendingRequest;
use serde_json::json;

use super::{Included, named};
use crate::api::{Answer, Api, answered, read, scalar};
use crate::ask_provider::{Names, balance, messages};
use crate::provider::http_failure;
use crate::{Balance, Delivery, DeliveryStatus, ProviderError, ReceivedMessage};

pub const PROVIDER: Included = Included {
    templates_need_sender: true,
    calls: true,
    calls_read_codes: true,
    schedules: true,
    status: Some(|api, id| Box::pin(status(api, id))),
    credit: Some(|api, _| Box::pin(credit(api))),
    received: Some(|api, _| Box::pin(received(api))),
    ..Included::new("ippanel", "https://edge.ippanel.com/v1", |api, delivery| {
        Box::pin(send(api, delivery))
    })
};

async fn send(api: &Api, delivery: &Delivery) -> Result<String, ProviderError> {
    let recipients = [format!("+98{}", &delivery.to[1..])];
    let body = if let Some(template) = &delivery.template {
        json!({
            "sending_type": "pattern",
            "from_number": api.sender,
            "code": template,
            "recipients": recipients,
            "params": named(delivery),
        })
    } else if delivery.voice {
        json!({
            "sending_type": "votp",
            "message": delivery.text,
            "params": { "recipients": recipients },
        })
    } else {
        let mut body = json!({
            "sending_type": "webservice",
            "from_number": api.sender,
            "message": delivery.text,
            "params": { "recipients": recipients },
        });
        if let Some(at) = delivery.at {
            body["send_time"] = json!(at.strftime("%Y-%m-%d %H:%M:%S").to_string());
        }

        body
    };

    let answer = read(api.post("/api/send").header("Authorization", &api.key).json(body)).await?;
    let meta = &answer.body["meta"];
    if !meta["status"].is_boolean() {
        return Err(answer.unreadable());
    }
    if meta["status"] != true {
        let reason = answered(&scalar(&meta["message"]), answer.status.into());

        return Err(if answer.status < 500 {
            ProviderError::Rejected(http_failure(answer.status.into()), reason)
        } else {
            ProviderError::Unknown(reason)
        });
    }

    match scalar(&answer.body["data"]["message_outbox_ids"][0]) {
        id if id.is_empty() => Err(answer.unreadable()),
        id => Ok(id),
    }
}

async fn status(api: &Api, id: &str) -> Result<DeliveryStatus, ProviderError> {
    let answer = ask(api, api.get("/api/report/recipients").query([("bulk_id", id)])).await?;
    let Some(recipient) = answer.body["data"].get(0) else {
        return Ok(DeliveryStatus::Unknown);
    };

    Ok(match scalar(&recipient["message_status"]).as_str() {
        "" => DeliveryStatus::Pending,
        "0" | "1" => DeliveryStatus::Sent,
        "2" => DeliveryStatus::Delivered,
        "3" => DeliveryStatus::Undelivered,
        "4" => DeliveryStatus::Blocked,
        _ => DeliveryStatus::Unknown,
    })
}

async fn credit(api: &Api) -> Result<Balance, ProviderError> {
    let answer = ask(api, api.get("/api/payment/credit/mine")).await?;

    balance(&answer, &answer.body["data"]["credit"], "")
}

async fn received(api: &Api) -> Result<Vec<ReceivedMessage>, ProviderError> {
    let answer = ask(
        api,
        api.post("/api/report/messages-inbox")
            .json(json!({ "page": 1, "per_page": 100 })),
    )
    .await?;
    let names = Names {
        id: "messages_inbox_id",
        from: "from",
        to: "number",
        text: "message",
        at: "time",
    };

    Ok(messages(&answer.body["data"], &names))
}

/// Makes a request that sends nothing.
async fn ask(api: &Api, request: PendingRequest) -> Result<Answer, ProviderError> {
    let answer = read(request.header("Authorization", &api.key)).await?;
    let meta = &answer.body["meta"];
    if !meta["status"].is_boolean() {
        return Err(answer.unreadable());
    }
    if meta["status"] != true {
        return Err(ProviderError::Rejected(
            http_failure(answer.status.into()),
            answered(&scalar(&meta["message"]), answer.status.into()),
        ));
    }

    Ok(answer)
}
