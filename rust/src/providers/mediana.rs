//! <https://apidoc.mediana.ir/>

use laravel::http::client::PendingRequest;
use serde_json::json;

use super::{Included, named};
use crate::api::{Answer, Api, answered, read, scalar};
use crate::ask_provider::{Names, balance, messages};
use crate::provider::{http_failure, http_failure_of};
use crate::{Balance, Delivery, DeliveryStatus, ProviderError, ReceivedMessage};

pub const PROVIDER: Included = Included {
    needs_sender: false,
    calls: true,
    calls_read_codes: true,
    status: Some(|api, id| Box::pin(status(api, id))),
    credit: Some(|api, _| Box::pin(credit(api))),
    received: Some(|api, _| Box::pin(received(api))),
    ..Included::new("mediana", "https://api.mediana.ir", |api, delivery| {
        Box::pin(send(api, delivery))
    })
};

async fn send(api: &Api, delivery: &Delivery) -> Result<String, ProviderError> {
    let (path, mut body) = if let Some(template) = &delivery.template {
        (
            "/sms/v1/send/pattern",
            json!({ "recipients": [delivery.to], "patternCode": template, "parameters": named(delivery) }),
        )
    } else if delivery.voice {
        (
            "/Voip/v1/send/otp",
            json!({ "recipient": delivery.to, "otp": delivery.text }),
        )
    } else {
        (
            "/sms/v1/send/sms",
            json!({ "recipients": [delivery.to], "messageText": delivery.text }),
        )
    };
    // Without a line, Mediana chooses one for this type of message. A call has none.
    if !delivery.voice {
        if api.sender.is_empty() {
            body["type"] = json!("Informational");
        } else {
            body["sendingNumber"] = json!(api.sender);
        }
    }

    let answer = read(api.post(path).header("X-API-KEY", &api.key).json(body)).await?;
    let (meta, data) = (&answer.body["meta"], &answer.body["data"]);
    if !meta.is_object() {
        return Err(answer.unreadable());
    }
    if answer.status >= 300 {
        let code = meta["errors"][0]["errorcode"].as_i64().filter(|code| *code != 0);
        let code = code.unwrap_or(answer.status.into());
        let reason = answered(&scalar(&meta["errormessage"]), code);

        return Err(match code {
            1041 | 1047 => ProviderError::Refused(reason),
            1021 => ProviderError::Unknown(reason),
            _ if answer.status >= 500 => ProviderError::Unknown(reason),
            _ => ProviderError::Rejected(http_failure_of(code, answer.status), reason),
        });
    }

    let id = scalar(&data["requestid"]);
    if data["succeed"] == false {
        return Err(ProviderError::Rejected(
            http_failure(answer.status.into()),
            answered(&scalar(&data["message"]), answer.status.into()),
        ));
    }
    if id.is_empty() {
        return Err(answer.unreadable());
    }
    if data["smsitems"][0]["isinblacklist"] == true {
        return Err(ProviderError::Refused("the number is on the blacklist".into()));
    }

    Ok(id)
}

async fn status(api: &Api, id: &str) -> Result<DeliveryStatus, ProviderError> {
    let request = api
        .get("/sms/v1/send-requests/status/{id}")
        .url_parameters([("id", id)]);
    let answer = ask(api, request).await?;
    let data = &answer.body["data"];
    let state = data["smsitems"][0]["status"].as_str().or(data["status"].as_str());

    Ok(match state {
        Some("PendingApproval") => DeliveryStatus::Pending,
        Some("SendToOperator") => DeliveryStatus::Sent,
        Some("Delivered") => DeliveryStatus::Delivered,
        Some("Undelivered") => DeliveryStatus::Undelivered,
        Some("MessageBlackListed") => DeliveryStatus::Blocked,
        Some("Failed" | "Canceled") => DeliveryStatus::Failed,
        _ => DeliveryStatus::Unknown,
    })
}

async fn credit(api: &Api) -> Result<Balance, ProviderError> {
    let answer = ask(api, api.get("/sms/v1/account/balance")).await?;

    balance(&answer, &answer.body["data"]["balance"], "")
}

async fn received(api: &Api) -> Result<Vec<ReceivedMessage>, ProviderError> {
    let query = [("skip", "0"), ("take", "100"), ("sort", "ReceiveDateTime:desc")];
    let answer = ask(api, api.get("/sms/v1/send-requests/inbox").query(query)).await?;
    let names = Names {
        id: "receiveid",
        from: "sourceaddress",
        to: "destinationaddress",
        text: "messagetext",
        at: "receivedatetime",
    };

    Ok(messages(&answer.body["data"], &names))
}

/// Makes a request that sends nothing.
async fn ask(api: &Api, request: PendingRequest) -> Result<Answer, ProviderError> {
    let answer = read(request.header("X-API-KEY", &api.key)).await?;
    let meta = &answer.body["meta"];
    if !meta.is_object() {
        return Err(answer.unreadable());
    }
    if answer.status >= 300 {
        return Err(ProviderError::Rejected(
            http_failure(answer.status.into()),
            answered(&scalar(&meta["errormessage"]), answer.status.into()),
        ));
    }

    Ok(answer)
}
