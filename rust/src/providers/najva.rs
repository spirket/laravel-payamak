//! Najva's API is Kavenegar's, but it reads the values from the address, and it takes one space less in token10.
//!
//! <https://developers.najva.com/>

use std::slice;

use super::{Included, Results, destinations, kavenegar, single};
use crate::api::{Api, read};
use crate::ask_provider::balance;
use crate::{Balance, Delivery, DeliveryStatus, ProviderError, ReceivedMessage};

pub const PROVIDER: Included = Included {
    needs_sender: false,
    templates_need_sender: true,
    positional: true,
    many: Some(|api, deliveries| Box::pin(texts(api, deliveries))),
    // The documentation has no limit. The numbers are in the address, so it can't be long.
    at_once: 100,
    schedules: true,
    status: Some(|api, id| Box::pin(status(api, id))),
    credit: Some(|api, _| Box::pin(credit(api))),
    received: Some(|api, _| Box::pin(received(api))),
    ..Included::new("najva", "https://sms.najva.com/v1", |api, delivery| {
        Box::pin(send(api, delivery))
    })
};

async fn send(api: &Api, delivery: &Delivery) -> Result<String, ProviderError> {
    let deliveries = slice::from_ref(delivery);
    if delivery.template.is_none() {
        return single(texts(api, deliveries).await);
    }
    let mut query = kavenegar::template(delivery, [0, 0, 0, 4, 8])?;
    if !api.sender.is_empty() {
        query.push(("sender", (&api.sender).into()));
    }
    let answer = read(kavenegar::request(api, "verify/lookup.json").query(query)).await?;

    single(kavenegar::results(&answer, deliveries))
}

async fn texts(api: &Api, deliveries: &[Delivery]) -> Results {
    let mut query = vec![
        ("receptor", destinations(deliveries)),
        ("message", deliveries[0].text.clone()),
    ];
    if !api.sender.is_empty() {
        query.push(("sender", api.sender.clone()));
    }
    if let Some(at) = deliveries[0].at {
        query.push(("date", at.as_second().to_string()));
    }
    let answer = read(kavenegar::request(api, "sms/send.json").query(query)).await?;

    kavenegar::results(&answer, deliveries)
}

async fn status(api: &Api, id: &str) -> Result<DeliveryStatus, ProviderError> {
    let answer = kavenegar::ask(kavenegar::request(api, "sms/status.json").query([("messageid", id)])).await?;

    Ok(kavenegar::delivery_status(&answer))
}

async fn credit(api: &Api) -> Result<Balance, ProviderError> {
    let request = api
        .get("/{key}/balance.json")
        .url_parameters([("key", api.key.as_str())]);
    let answer = kavenegar::ask(request).await?;

    balance(&answer, &answer.body["entries"]["balance"], "")
}

async fn received(api: &Api) -> Result<Vec<ReceivedMessage>, ProviderError> {
    if api.sender.is_empty() {
        return Err(ProviderError::Rejected("NAJVA_SENDER isn't set".into()));
    }
    let query = [("linenumber", api.sender.as_str()), ("isread", "0")];
    let answer = kavenegar::ask(kavenegar::request(api, "sms/receive.json").query(query)).await?;

    Ok(kavenegar::inbox(&answer))
}
