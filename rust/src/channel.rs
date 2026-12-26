use laravel::notification;

use crate::Message;
use crate::payamak::to;

/// The notification channel. A notification builds a [`Message`] for it, and the notifiable returns its number:
///
/// ```
/// use laravel::notification;
/// use laravel::notification::Receives;
/// use laravel_payamak::{Message, Payamak};
/// # use serde::{Deserialize, Serialize};
///
/// # #[derive(Clone, Serialize, Deserialize)]
/// pub struct User {
///     pub mobile: Option<String>,
/// }
///
/// impl Receives<Payamak> for User {
///     fn route(&self) -> Option<String> {
///         self.mobile.clone()
///     }
/// }
///
/// # #[derive(Clone, Serialize, Deserialize)]
/// pub struct OrderSent {
///     pub number: i64,
/// }
///
/// #[notification]
/// impl OrderSent {
///     #[via(Payamak)]
///     fn payamak(&self, _user: &User) -> Message {
///         Message::text(format!("سفارش {} ارسال شد.", self.number))
///     }
/// }
/// ```
#[derive(Clone, Copy, Debug)]
pub struct Payamak;

#[notification::channel(name = "payamak")]
impl Payamak {
    async fn send(number: String, message: Message) -> laravel::Result<()> {
        to(number).message(message).await.map_err(crate::Error::for_queue)?;

        Ok(())
    }

    fn check(message: &Message) -> laravel::Result<()> {
        message.check()?;

        Ok(())
    }
}
