#![doc = include_str!("../README.md")]
#![warn(missing_docs)]

mod actions;
mod api;
mod channel;
mod config;
mod error;
mod fake;
mod inbox;
mod message;
mod payamak;
mod provider;
mod providers;
mod queries;
mod templates;

pub use channel::Payamak;
pub use config::{Account, PayamakConfig, PayamakServiceProvider, Template};
pub use error::{Attempt, Error};
pub use fake::{PayamakFake, Sent, fake};
pub use inbox::inbox;
pub use message::{Delivery, Message, Param};
pub use payamak::{MessageFailed, MessageSent, Pending, Receipt, to};
pub use provider::{Provider, ProviderError};
pub use templates::FindTemplate;
