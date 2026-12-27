use std::fmt;
use std::pin::Pin;

use laravel::http::client::{self, reqwest};

use crate::Delivery;

/// Sends messages through a service that this package doesn't have. Add it with
/// [`PayamakServiceProvider::with_provider`](crate::PayamakServiceProvider::with_provider).
///
/// ```
/// use laravel::http::client;
/// use laravel_payamak::{Delivery, Provider, ProviderError};
///
/// struct MyPanel;
///
/// impl Provider for MyPanel {
///     async fn send(&self, delivery: &Delivery) -> Result<String, ProviderError> {
///         let response = client::post("https://sms.example.com/send")
///             .json(serde_json::json!({ "to": delivery.to, "text": delivery.text }))
///             .send()
///             .await?;
///         if response.client_error() {
///             return Err(ProviderError::Rejected(format!("HTTP {}", response.status())));
///         }
///
///         Ok(response.text().into_owned())
///     }
/// }
/// ```
pub trait Provider: Send + Sync + 'static {
    /// Whether the provider can make voice calls. [`send`](Self::send) then gets them too, with
    /// [`Delivery::voice`]. Without it, a call skips the provider.
    const CALLS: bool = false;

    /// Returns the provider's number for the message once the provider accepts it.
    fn send(&self, delivery: &Delivery) -> impl Future<Output = Result<String, ProviderError>> + Send;
}

/// A provider's answer that isn't a success.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ProviderError {
    /// The provider certainly didn't send the message, so failover goes on.
    Rejected(String),
    /// No provider should send the message, because the number is wrong or its owner blocked messages like this one.
    Refused(String),
    /// The message may have been sent, such as when the answer never came.
    Unknown(String),
}

impl ProviderError {
    /// The provider's answer in its own words, or why there is none.
    pub fn reason(&self) -> &str {
        match self {
            Self::Rejected(reason) | Self::Refused(reason) | Self::Unknown(reason) => reason,
        }
    }

    /// What the answer to a repeated request means for the message. The provider can refuse the second request and still
    /// have sent the first.
    pub(crate) fn repeated(self) -> Self {
        match self {
            Self::Rejected(reason) => Self::Unknown(reason),
            other => other,
        }
    }
}

impl fmt::Display for ProviderError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.reason())
    }
}

impl std::error::Error for ProviderError {}

/// A request without an answer. It is [`Rejected`](ProviderError::Rejected) only when it never reached the provider. The
/// URL isn't in the reason, because it can have the key.
impl From<client::Error> for ProviderError {
    fn from(error: client::Error) -> Self {
        match error {
            client::Error::Connection(connection) => {
                let cause = std::error::Error::source(&connection);
                let request = cause.and_then(|cause| cause.downcast_ref::<reqwest::Error>());
                // A connection that a test's fake failed has no cause.
                let never_connected = request.map_or(!connection.is_timeout(), |error| error.is_connect());
                if never_connected {
                    Self::Rejected("couldn't connect to the provider".into())
                } else if connection.is_timeout() {
                    Self::Unknown("the provider didn't answer in time".into())
                } else {
                    Self::Unknown("the connection broke before the provider answered".into())
                }
            }
            client::Error::Status(response) => from_status(response.status().as_u16()),
            client::Error::Decode(error) => from_status(error.status().as_u16()),
            client::Error::Invalid(_) => Self::Rejected("the request couldn't be made".into()),
            _ => Self::Unknown("the request failed".into()),
        }
    }
}

/// What an answer means when only its status can be read.
pub(crate) fn from_status(status: u16) -> ProviderError {
    let reason = format!("the provider answered with HTTP {status}");
    match status {
        ..300 => ProviderError::Unknown(format!("{reason} and something that this package can't read")),
        503 => ProviderError::Rejected(reason),
        408 | 500.. => ProviderError::Unknown(reason),
        _ => ProviderError::Rejected(reason),
    }
}

pub(crate) type Sending<'a> = Pin<Box<dyn Future<Output = Result<String, ProviderError>> + Send + 'a>>;

/// A [`Provider`] of any type.
pub(crate) trait AnyProvider: Send + Sync {
    fn calls(&self) -> bool;
    fn send_boxed<'a>(&'a self, delivery: &'a Delivery) -> Sending<'a>;
}

impl<P: Provider> AnyProvider for P {
    fn calls(&self) -> bool {
        P::CALLS
    }

    fn send_boxed<'a>(&'a self, delivery: &'a Delivery) -> Sending<'a> {
        Box::pin(self.send(delivery))
    }
}
