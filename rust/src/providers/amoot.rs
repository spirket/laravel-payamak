//! <https://hub.amootsoft.com/payamak/docs/>

use std::slice;

use serde_json::Value;

use super::{Included, Results, entry_of, is_to, single};
use crate::api::{Answer, Api, answered, read, scalar};
use crate::{Delivery, ProviderError};

pub const PROVIDER: Included = Included {
    numeric_templates: true,
    positional: true,
    many: Some(|api, deliveries| Box::pin(texts(api, deliveries))),
    // The documentation has no limit.
    at_once: 100,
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
        return Err(ProviderError::Rejected(
            "a value of the template has a comma, which separates the values here".into(),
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
        state => Err(ProviderError::Rejected(format!("the message's status is {state}"))),
    }
}
