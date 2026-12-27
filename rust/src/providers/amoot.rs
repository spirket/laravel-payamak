//! <https://hub.amootsoft.com/payamak/docs/>

use std::slice;

use serde_json::Value;

use super::{Included, Results, entry_of, is_to, single};
use crate::api::{Answer, Api, answered, read, scalar};
use crate::ask_provider::{Names, balance, messages};
use crate::{Balance, Delivery, DeliveryStatus, Failure, ProviderError, ReceivedMessage};

pub const PROVIDER: Included = Included {
    numeric_templates: true,
    positional: true,
    many: Some(|api, deliveries| Box::pin(texts(api, deliveries))),
    // The documentation has no limit.
    at_once: 100,
    status: Some(|api, id| Box::pin(status(api, id))),
    credit: Some(|api, _| Box::pin(credit(api))),
    received: Some(|api, _| Box::pin(received(api))),
    ..Included::new("amoot", "https://portal.amootsms.com/rest", |api, delivery| {
        Box::pin(send(api, delivery))
    })
};

async fn send(api: &Api, delivery: &Delivery) -> Result<String, ProviderError> {
    let deliveries = slice::from_ref(delivery);
    let Some(template) = &delivery.template else {
        return single(texts(api, deliveries).await);
    };
    let mobile = &delivery.to[1..];
    let values: Vec<&str> = delivery.params.iter().map(|param| param.value.as_str()).collect();
    let values = values.join(",");
    if values.matches(',').count() >= delivery.params.len().max(1) {
        return Err(ProviderError::rejected(
            "a value of the template has a comma, which separates the values here",
        ));
    }
    let mut form = vec![
        ("Mobile", mobile),
        ("PatternCodeID", template),
        ("PatternValues", &values),
    ];
    let path = if api.sender.is_empty() || api.sender == "public" {
        "/SendWithPattern"
    } else {
        form.push(("LineNumber", &api.sender));

        "/SendWithPatternOWN"
    };

    single(request(api, path, form, deliveries).await)
}

async fn texts(api: &Api, deliveries: &[Delivery]) -> Results {
    let numbers: Vec<&str> = deliveries.iter().map(|delivery| &delivery.to[1..]).collect();
    let numbers = numbers.join(",");
    let form = vec![
        // A time in the past sends the message now. This one is the documentation's.
        ("SendDateTime", "2020-01-01 12:00:00"),
        ("SMSMessageText", &deliveries[0].text),
        ("LineNumber", &api.sender),
        ("Mobiles", &numbers),
    ];

    request(api, "/SendSimple", form, deliveries).await
}

async fn request(api: &Api, path: &str, form: Vec<(&str, &str)>, deliveries: &[Delivery]) -> Results {
    let answer = read(api.post(path).header("Authorization", &api.key).form(form)).await?;
    let data = &answer.body["data"];
    if data.is_object() {
        // A template gets one message without a list.
        return Ok(vec![result(&answer, data)]);
    }
    let results = deliveries.iter().map(|delivery| {
        let message = entry_of(data, deliveries, |message| is_to(&message["mobile"], delivery));

        result(&answer, message)
    });

    Ok(results.collect())
}

fn result(answer: &Answer, message: &Value) -> Result<String, ProviderError> {
    let mut state = scalar(&answer.body["status"]);
    let own_state = scalar(&message["status"]);
    if state == "Success" && !own_state.is_empty() {
        state = own_state;
    }

    let id = scalar(&message["messageid"]);
    match state.as_str() {
        "Success" if !id.is_empty() => Ok(id),
        "" | "Success" => Err(answer.unreadable()),
        state if answer.status >= 500 => Err(ProviderError::Unknown(answered(state, answer.status.into()))),
        state => Err(ProviderError::Rejected(
            failure(state),
            format!("the message's status is {state}"),
        )),
    }
}

async fn status(api: &Api, id: &str) -> Result<DeliveryStatus, ProviderError> {
    let answer = ask(api, "/GetDelivery", &[("MessageID", id)]).await?;

    // The documentation has no list of these codes. This one is from https://github.com/datamweb/sms-rocket.
    Ok(match scalar(&answer.body["data"]["deliverytype"]).as_str() {
        "400" | "900" => DeliveryStatus::Pending,
        "0" | "8" | "200" | "501" | "502" => DeliveryStatus::Sent,
        "1" => DeliveryStatus::Delivered,
        "2" => DeliveryStatus::Undelivered,
        "35" => DeliveryStatus::Blocked,
        "3" | "16" | "300" | "950" | "951" | "952" => DeliveryStatus::Failed,
        _ => DeliveryStatus::Unknown,
    })
}

async fn credit(api: &Api) -> Result<Balance, ProviderError> {
    let answer = ask(api, "/AccountStatus", &[]).await?;

    balance(&answer, &answer.body["remaindcredit"], "rial")
}

async fn received(api: &Api) -> Result<Vec<ReceivedMessage>, ProviderError> {
    let answer = ask(api, "/RecieveNewMessages", &[("Count", "100")]).await?;
    let names = Names {
        id: "receivemessageid",
        from: "mobile",
        to: "linenumber",
        text: "smsmessagetext",
        at: "recievedatetime",
    };

    Ok(messages(&answer.body["data"], &names))
}

/// Makes a request that sends nothing.
async fn ask(api: &Api, path: &str, form: &[(&str, &str)]) -> Result<Answer, ProviderError> {
    let answer = read(api.post(path).header("Authorization", &api.key).form(form)).await?;
    match scalar(&answer.body["status"]).as_str() {
        "Success" => Ok(answer),
        "" => Err(answer.unreadable()),
        state => Err(ProviderError::Rejected(
            failure(state),
            format!("the answer's status is {state}"),
        )),
    }
}

/// The kind of failure that a code means.
fn failure(code: &str) -> Failure {
    match code {
        "NotEnoughCredit" => Failure::NoCredit,
        "UserNameOrPassword_Invalid" => Failure::InvalidKey,
        _ => Failure::Rejected,
    }
}
