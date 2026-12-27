//! <https://docs.farazsms.com/>

use laravel::http::client::PendingRequest;
use serde_json::json;

use super::{Included, named};
use crate::api::{Answer, Api, answered, read, scalar};
use crate::ask_provider::{Names, balance, messages};
use crate::provider::{from_status, http_failure};
use crate::{Balance, Delivery, DeliveryStatus, Failure, ProviderError, ReceivedMessage};

pub const PROVIDER: Included = Included {
    templates_need_sender: true,
    calls: true,
    calls_read_codes: true,
    // The same Idempotency-Key gets the first answer again, not a new message.
    confirm: Some(|api, delivery| Box::pin(async move { send(api, delivery).await.map_err(ProviderError::repeated) })),
    status: Some(|api, id| Box::pin(status(api, id))),
    credit: Some(|api, _| Box::pin(credit(api))),
    received: Some(|api, _| Box::pin(received(api))),
    ..Included::new("farazsms", "https://api.iranpayamak.com/ws/v1", |api, delivery| {
        Box::pin(send(api, delivery))
    })
};

async fn send(api: &Api, delivery: &Delivery) -> Result<String, ProviderError> {
    let (path, body) = if delivery.voice {
        (
            "/voice-otp/send",
            json!({ "recipient": delivery.to, "code": delivery.text }),
        )
    } else if let Some(template) = &delivery.template {
        (
            "/sms/pattern",
            json!({
                "code": template,
                "attributes": named(delivery),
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
            error = ProviderError::rejected("the provider refused the message");
        }
        if let (ProviderError::Rejected(_, reason) | ProviderError::Unknown(reason), false) =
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
        Some(state @ "insufficient-balance") => Err(ProviderError::Rejected(
            Failure::NoCredit,
            format!("the message's status is {state}"),
        )),
        Some(state @ ("rejected" | "cancelled" | "canceled")) => {
            Err(ProviderError::rejected(format!("the message's status is {state}")))
        }
        _ => Ok(id),
    }
}

async fn status(api: &Api, id: &str) -> Result<DeliveryStatus, ProviderError> {
    let answer = ask(api, api.get("/send_request/{id}/items").url_parameters([("id", id)])).await?;

    Ok(match answer.body["data"]["data"][0]["status"].as_str() {
        Some("not-started" | "in-queue") => DeliveryStatus::Pending,
        Some("sent") => DeliveryStatus::Sent,
        Some("delivered") => DeliveryStatus::Delivered,
        Some("delivery-failure") => DeliveryStatus::Undelivered,
        Some("blacklist") => DeliveryStatus::Blocked,
        Some("send-failure" | "system-error") => DeliveryStatus::Failed,
        _ => DeliveryStatus::Unknown,
    })
}

async fn credit(api: &Api) -> Result<Balance, ProviderError> {
    let answer = ask(api, api.get("/account/balance")).await?;

    balance(&answer, &answer.body["data"]["balanceamount"], "toman")
}

async fn received(api: &Api) -> Result<Vec<ReceivedMessage>, ProviderError> {
    let answer = ask(api, api.get("/inbox").query([("limit", "100")])).await?;
    let names = Names {
        id: "",
        from: "from",
        to: "to",
        text: "text",
        // The provider writes it this way.
        at: "recievedat",
    };

    Ok(messages(&answer.body["data"]["data"], &names))
}

/// Makes a request that sends nothing.
async fn ask(api: &Api, request: PendingRequest) -> Result<Answer, ProviderError> {
    let answer = read(request.header("Api-Key", &api.key)).await?;
    if answer.status < 300 && answer.body["status"] == "success" {
        return Ok(answer);
    }

    Err(match scalar(&answer.body["message"]) {
        message if message.is_empty() => answer.unreadable(),
        message => ProviderError::Rejected(
            http_failure(answer.status.into()),
            answered(&message, answer.status.into()),
        ),
    })
}
