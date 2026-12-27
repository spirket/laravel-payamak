use std::fmt;

use laravel::queue::Refused;

/// One provider's part in a message that failed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Attempt {
    /// The provider's name.
    pub provider: String,
    /// What the provider answered, or why it couldn't be reached.
    pub reason: String,
}

/// Why a message wasn't sent.
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Error {
    /// The message can't be sent as it is, such as one to a wrong number, or the settings are wrong. No provider was
    /// asked.
    Invalid(String),
    /// The application's own [`FindTemplate`](crate::FindTemplate) couldn't read the template. No provider was asked, and it
    /// is safe to try again.
    Template(String),
    /// No provider sent the message. It is safe to try again.
    Failed {
        /// Every provider that was tried, in order.
        attempts: Vec<Attempt>,
        /// Whether the number is the problem: it doesn't exist, or its owner blocked messages like this one. Other
        /// providers aren't tried.
        recipient: bool,
    },
    /// A provider may have sent the message, such as when its answer never came. Sending again could deliver it twice.
    Unconfirmed {
        /// Every provider that was tried, in order.
        attempts: Vec<Attempt>,
    },
    /// A provider didn't answer [`status`](crate::status), [`credit`](crate::credit), or [`received`](crate::received).
    /// Nothing was sent, and it is safe to ask again.
    Request {
        /// The provider's name.
        provider: String,
        /// What the provider answered, or why it couldn't be reached.
        reason: String,
    },
}

impl Error {
    /// Whether the queue must not send the message again.
    pub fn is_permanent(&self) -> bool {
        !matches!(
            self,
            Self::Failed { recipient: false, .. } | Self::Template(_) | Self::Request { .. }
        )
    }

    /// The error for a queued notification, which stops trying after a permanent one.
    pub(crate) fn for_queue(self) -> laravel::Error {
        if self.is_permanent() {
            Refused::new(self.to_string()).into()
        } else {
            self.into()
        }
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let attempts = match self {
            Self::Invalid(reason) | Self::Template(reason) => return f.write_str(reason),
            Self::Request { provider, reason } => return write!(f, "{provider}: {reason}"),
            Self::Failed { attempts, .. } => {
                f.write_str("the text message wasn't sent: ")?;
                attempts
            }
            Self::Unconfirmed { attempts } => {
                f.write_str("the text message may have been sent, but no provider confirmed it: ")?;
                attempts
            }
        };
        for (i, attempt) in attempts.iter().enumerate() {
            let separator = if i == 0 { "" } else { "; " };
            write!(f, "{separator}{}: {}", attempt.provider, attempt.reason)?;
        }

        Ok(())
    }
}

impl std::error::Error for Error {}
