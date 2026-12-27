#![doc = include_str!("../README.md")]
#![warn(missing_docs)]

mod accounts;
mod actions;
mod api;
mod ask_provider;
mod channel;
mod config;
mod credits;
mod error;
mod fake;
mod inbox;
mod message;
mod payamak;
mod provider;
mod providers;
mod publish;
mod queries;
mod templates;

pub use accounts::FindAccounts;
pub use ask_provider::{Balance, DeliveryStatus, ReceivedMessage, credit, received, status};
pub use channel::Payamak;
pub use config::{Account, PayamakConfig, PayamakServiceProvider, Template};
pub use credits::{CreditLow, ProviderCredit, credits};
pub use error::{Attempt, Error, Failure};
pub use fake::{PayamakFake, Sent, fake};
pub use inbox::inbox;
pub use message::{Delivery, Message, Param};
pub use payamak::{MessageFailed, MessageSent, Pending, Receipt, SendResult, to, to_many};
pub use provider::{Provider, ProviderError};
pub use templates::FindTemplate;
