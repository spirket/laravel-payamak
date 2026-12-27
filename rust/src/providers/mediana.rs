//! <https://apidoc.mediana.ir/>

use serde_json::json;

use super::{Included, named};
use crate::api::{Api, answered, read, scalar};
use crate::{Delivery, ProviderError};

pub const PROVIDER: Included = Included {
    needs_sender: false,
    calls: true,
    calls_read_codes: true,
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
            _ => ProviderError::Rejected(reason),
        });
    }

    let id = scalar(&data["requestid"]);
    if data["succeed"] == false {
        return Err(ProviderError::Rejected(answered(
            &scalar(&data["message"]),
            answer.status.into(),
        )));
    }
    if id.is_empty() {
        return Err(answer.unreadable());
    }
    if data["smsitems"][0]["isinblacklist"] == true {
        return Err(ProviderError::Refused("the number is on the blacklist".into()));
    }

    Ok(id)
}
