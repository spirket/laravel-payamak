//! Najva's API is Kavenegar's, but it reads the values from the address, and it takes one space less in token10.
//!
//! <https://developers.najva.com/>

use super::{Included, kavenegar};
use crate::api::{Api, read};
use crate::{Delivery, ProviderError};

pub const PROVIDER: Included = Included {
    needs_sender: false,
    templates_need_sender: true,
    positional: true,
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

    kavenegar::result(&read(kavenegar::request(api, path).query(query)).await?)
}
