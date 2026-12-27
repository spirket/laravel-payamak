//! <https://ippanelcom.github.io/Edge-Document/>

use serde_json::json;

use super::{Included, named};
use crate::api::{Api, answered, read, scalar};
use crate::{Delivery, ProviderError};

pub const PROVIDER: Included = Included {
    templates_need_sender: true,
    calls: true,
    calls_read_codes: true,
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
        json!({
            "sending_type": "webservice",
            "from_number": api.sender,
            "message": delivery.text,
            "params": { "recipients": recipients },
        })
    };

    let answer = read(api.post("/api/send").header("Authorization", &api.key).json(body)).await?;
    let meta = &answer.body["meta"];
    if !meta.is_object() {
        return Err(answer.unreadable());
    }
    if meta["status"] != true {
        let reason = answered(&scalar(&meta["message"]), answer.status.into());

        return Err(if answer.status < 500 {
            ProviderError::Rejected(reason)
        } else {
            ProviderError::Unknown(reason)
        });
    }

    match scalar(&answer.body["data"]["message_outbox_ids"][0]) {
        id if id.is_empty() => Err(answer.unreadable()),
        id => Ok(id),
    }
}
