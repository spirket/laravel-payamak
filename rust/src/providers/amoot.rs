//! <https://hub.amootsoft.com/payamak/docs/>

use super::Included;
use crate::api::{Api, answered, read, scalar};
use crate::{Delivery, ProviderError};

pub const PROVIDER: Included = Included {
    numeric_templates: true,
    positional: true,
    ..Included::new("amoot", "https://portal.amootsms.com/rest", |api, delivery| {
        Box::pin(send(api, delivery))
    })
};

async fn send(api: &Api, delivery: &Delivery) -> Result<String, ProviderError> {
    let mobile = &delivery.to[1..];
    let values: Vec<&str> = delivery.params.iter().map(|param| param.value.as_str()).collect();
    let values = values.join(",");
    let (path, form) = if let Some(template) = &delivery.template {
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
        if api.sender.is_empty() || api.sender == "public" {
            ("/SendWithPattern", form)
        } else {
            form.push(("LineNumber", &api.sender));

            ("/SendWithPatternOWN", form)
        }
    } else {
        let form = vec![
            // A time in the past sends the message now. This one is the documentation's.
            ("SendDateTime", "2020-01-01 12:00:00"),
            ("SMSMessageText", &delivery.text),
            ("LineNumber", &api.sender),
            ("Mobiles", mobile),
        ];

        ("/SendSimple", form)
    };

    let answer = read(api.post(path).header("Authorization", &api.key).form(form)).await?;
    // Text gets a list, and a template gets one message.
    let data = &answer.body["data"];
    let message = data.get(0).unwrap_or(data);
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
