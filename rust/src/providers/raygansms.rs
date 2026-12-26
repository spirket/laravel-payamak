//! <https://raygansms.com/Upload/RestFulSmsWebservice.pdf>

use serde_json::json;

use super::Included;
use crate::api::{Api, answered, read, scalar};
use crate::{Delivery, ProviderError};

pub const PROVIDER: Included = Included {
    key: "PASSWORD",
    username: true,
    templates: false,
    ..Included::new("raygansms", "https://www.raygansms.com/api/smsAPI", |api, delivery| {
        Box::pin(send(api, delivery))
    })
};

async fn send(api: &Api, delivery: &Delivery) -> Result<String, ProviderError> {
    let request = api
        .post("/SendMessage")
        .basic_auth(&api.username, &api.key)
        .json(json!({
            "PhoneNumber": api.sender,
            "Message": delivery.text,
            "Mobiles": [delivery.to],
            "UserGroupID": delivery.id.to_string(),
            // A time in the past sends the message now.
            "SendDateInTimeStamp": 0,
        }));
    let answer = read(request).await?;
    let Some(code) = answer.body["code"].as_i64() else {
        return Err(answer.unreadable());
    };
    let id = scalar(&answer.body["result"]);
    let reason = answered(&scalar(&answer.body["message"]), code);
    match code {
        0 if !id.is_empty() => Ok(id),
        1001..=2009 | 3003 | 3004 => Err(ProviderError::Rejected(reason)),
        _ => Err(ProviderError::Unknown(reason)),
    }
}
