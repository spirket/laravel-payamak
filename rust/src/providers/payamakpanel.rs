//! Melipayamak and Farapayamak are two accounts of one API.
//!
//! <https://www.melipayamak.com/api/> and <https://farapayamak.ir/content/webservice/>

use serde_json::{Value, json};

use super::Included;
use crate::api::{Answer, Api, answered, number, read_xml, scalar};
use crate::ask_provider::balance;
use crate::{Balance, Delivery, DeliveryStatus, Failure, ProviderError};

const URL: &str = "https://rest.payamak-panel.com/api/SendSMS";

pub const MELIPAYAMAK: Included = Included {
    username: true,
    numeric_templates: true,
    positional: true,
    // Only Melipayamak's documentation has voice calls.
    calls: true,
    call_url: Some("https://api.payamak-panel.com/post/Voice.asmx"),
    status: Some(|api, id| Box::pin(status(api, id))),
    credit: Some(|api, _| Box::pin(credit(api))),
    ..Included::new("melipayamak", URL, |api, delivery| {
        Box::pin(async move {
            if delivery.voice {
                call(api, delivery).await
            } else {
                send(api, delivery, true).await
            }
        })
    })
};

pub const FARAPAYAMAK: Included = Included {
    username: true,
    numeric_templates: true,
    positional: true,
    status: Some(|api, id| Box::pin(status(api, id))),
    credit: Some(|api, _| Box::pin(credit(api))),
    ..Included::new("farapayamak", URL, |api, delivery| Box::pin(send(api, delivery, false)))
};

/// `blacklist` says whether the code 35 is the blacklist. Otherwise it is any wrong input.
async fn send(api: &Api, delivery: &Delivery, blacklist: bool) -> Result<String, ProviderError> {
    let answer = if let Some(template) = &delivery.template {
        let text = delivery.values().join(";");
        if text.matches(';').count() >= delivery.params.len().max(1) {
            return Err(ProviderError::rejected(
                "a value of the template has a semicolon, which separates the values here",
            ));
        }

        api.json(
            "/BaseServiceNumber",
            json!({
                "username": api.username,
                "password": api.key,
                "text": text,
                "to": delivery.to,
                "bodyId": number(template),
            }),
        )
        .await?
    } else {
        api.json(
            "/SendSMS",
            json!({
                "username": api.username,
                "password": api.key,
                "to": delivery.to,
                "from": api.sender,
                "text": delivery.text,
                "isflash": false,
            }),
        )
        .await?
    };

    let value = scalar(&answer.body["value"]);
    let returned = match answer.body["retstatus"].as_i64() {
        Some(returned) if !answer.body["value"].is_null() => returned,
        _ => return Err(answer.unreadable()),
    };
    let is_id = value.len() > 3 && value.bytes().all(|byte| byte.is_ascii_digit());
    if is_id && returned == 1 {
        return Ok(value);
    }
    let code = if is_id {
        returned
    } else {
        value.parse().unwrap_or(returned)
    };
    if blacklist && (code == 35 || returned == 35) {
        return Err(ProviderError::Refused(answered("the number is on the blacklist", 35)));
    }

    let known = describe(code);
    let reason = answered(known.unwrap_or(&scalar(&answer.body["strretstatus"])), code);
    Err(match code {
        18 => ProviderError::Refused(reason),
        -6 | -100 => ProviderError::Unknown(reason),
        _ if known.is_none() && returned == 1 => ProviderError::Unknown(reason),
        _ => ProviderError::Rejected(failure(code), reason),
    })
}

/// <https://www.melipayamak.com/api/sendspeechtext/>
async fn call(api: &Api, delivery: &Delivery) -> Result<String, ProviderError> {
    let form = [
        ("username", &api.username),
        ("password", &api.key),
        ("text", &delivery.text),
        ("to", &delivery.to),
    ];
    let value = read_xml(api.post("/SendSpeechText").form(form)).await?;
    if value == "1" || value.len() >= 10 && value.bytes().all(|byte| byte.is_ascii_digit()) {
        return Ok(value);
    }

    let code = value.parse().ok();
    let Some((code, message)) = code.and_then(|code| Some((code, describe(code)?))) else {
        return Err(ProviderError::Unknown(format!("code {value}")));
    };
    let reason = answered(message, code);

    Err(if code == 18 {
        ProviderError::Refused(reason)
    } else {
        ProviderError::Rejected(failure(code), reason)
    })
}

async fn status(api: &Api, id: &str) -> Result<DeliveryStatus, ProviderError> {
    let body = json!({ "username": api.username, "password": api.key, "recID": id });
    let answer = ask(api, "/GetDeliveries2", body).await?;

    Ok(match scalar(&answer.body["value"]).as_str() {
        "400" => DeliveryStatus::Pending,
        "0" | "8" | "200" => DeliveryStatus::Sent,
        "1" => DeliveryStatus::Delivered,
        "2" => DeliveryStatus::Undelivered,
        "35" => DeliveryStatus::Blocked,
        "3" | "16" | "300" | "500" => DeliveryStatus::Failed,
        _ => DeliveryStatus::Unknown,
    })
}

async fn credit(api: &Api) -> Result<Balance, ProviderError> {
    let body = json!({ "username": api.username, "password": api.key });
    let answer = ask(api, "/GetCredit", body).await?;

    balance(&answer, &answer.body["value"], "messages")
}

/// Makes a request that sends nothing.
async fn ask(api: &Api, path: &str, body: Value) -> Result<Answer, ProviderError> {
    let answer = api.json(path, body).await?;
    match answer.body["retstatus"].as_i64() {
        Some(1) if !answer.body["value"].is_null() => Ok(answer),
        Some(code) if code != 1 => {
            let text = scalar(&answer.body["strretstatus"]);

            Err(ProviderError::Rejected(
                failure(code),
                answered(describe(code).unwrap_or(&text), code),
            ))
        }
        _ => Err(answer.unreadable()),
    }
}

/// What the codes mean, which come without a text.
fn describe(code: i64) -> Option<&'static str> {
    Some(match code {
        -112 => "the account's access is off",
        -111 => "the server's IP address isn't allowed",
        -110 => "an API key is needed in place of the password",
        -109 => "the allowed IP addresses must be set in the panel",
        -108 => "the server's IP address is blocked",
        -100 => "the provider had an internal error",
        -10 => "a value of the template has a link, an IP address, or an email address",
        -7 => "the sender line has a problem",
        -6 => "the provider had an internal error",
        -5 => "the values don't match the template",
        -4 => "the template doesn't exist or isn't approved",
        -3 => "the sender line isn't defined",
        -2 => "only one number is allowed",
        -1 => "the account can't use this web service",
        0 => "the username or the API key is wrong",
        2 => "the account doesn't have enough credit",
        3 => "the daily limit is reached",
        4 => "the volume limit is reached",
        5 => "the sender line is wrong",
        6 => "the provider is updating its system",
        7 => "the text has a filtered word",
        9 => "public lines can't send through the web service",
        10 => "the account isn't active",
        11 => "the message wasn't sent",
        12 => "the account's documents aren't complete",
        14 => "the text has a link",
        15 => "a message to more than one number needs «لغو11» at its end",
        16 => "the message has no recipient",
        17 => "the text is empty",
        18 => "the number is wrong",
        19 => "the limit of the web service is reached",
        _ => return None,
    })
}

/// The kind of failure that a code means.
fn failure(code: i64) -> Failure {
    match code {
        -110 | 0 => Failure::InvalidKey,
        -4 => Failure::TemplateMissing,
        2 => Failure::NoCredit,
        3 | 4 | 19 => Failure::RateLimited,
        6 => Failure::Unreachable,
        _ => Failure::Rejected,
    }
}
