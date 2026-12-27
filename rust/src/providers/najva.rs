//! Najva's API is Kavenegar's, but it reads the values from the address, and it takes one space less in token10.
//!
//! <https://developers.najva.com/>

use super::{Included, kavenegar};
use crate::api::{Api, read};
use crate::ask_provider::balance;
use crate::{Balance, Delivery, DeliveryStatus, ProviderError, ReceivedMessage};

pub const PROVIDER: Included = Included {
    needs_sender: false,
    templates_need_sender: true,
    positional: true,
    schedules: true,
    status: Some(|api, id| Box::pin(status(api, id))),
    credit: Some(|api, _| Box::pin(credit(api))),
    received: Some(|api, _| Box::pin(received(api))),
    ..Included::new("najva", "https://sms.najva.com/v1", |api, delivery| {
        Box::pin(send(api, delivery))
    })
};

async fn send(api: &Api, delivery: &Delivery) -> Result<String, ProviderError> {
    let (path, mut query) = if delivery.template.is_some() {
        ("verify/lookup.json", kavenegar::template(delivery, [0, 0, 0, 4, 8])?)
    } else {
        (
            "sms/send.json",
            vec![
                ("receptor", (&delivery.to).into()),
                ("message", (&delivery.text).into()),
            ],
        )
    };
    if !api.sender.is_empty() {
        query.push(("sender", (&api.sender).into()));
    }
    if let Some(at) = delivery.at {
        query.push(("date", at.as_second().to_string().into()));
    }

    kavenegar::result(&read(kavenegar::request(api, path).query(query)).await?)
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
