use std::fmt;

use laravel::queue::Refused;
use serde::{Deserialize, Serialize};

use crate::ProviderError;

/// Why a provider failed, for your own text or alert. The provider's words are in the reason beside it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
#[non_exhaustive]
pub enum Failure {
    /// The provider couldn't be reached, or it said that it is down or busy.
    Unreachable,
    /// Too many requests or messages for now, such as a limit for each minute or each day.
    RateLimited,
    /// The account doesn't have enough credit.
    NoCredit,
    /// The key, the username, or the password is wrong.
    InvalidKey,
    /// The provider doesn't have the template, or hasn't approved it.
    TemplateMissing,
    /// The number is the problem: it is wrong, or its owner blocked messages like this one.
    Refused,
    /// The answer never came or can't be read, so the message may have been sent.
    NoAnswer,
    /// The provider didn't send the message for another reason, such as a wrong sender line.
    Rejected,
}

impl Failure {
    /// The code, such as `no_credit`.
    pub const fn as_str(self) -> &'static str {
        match self {
            Self::Unreachable => "unreachable",
            Self::RateLimited => "rate_limited",
            Self::NoCredit => "no_credit",
            Self::InvalidKey => "invalid_key",
            Self::TemplateMissing => "template_missing",
            Self::Refused => "refused",
            Self::NoAnswer => "no_answer",
            Self::Rejected => "rejected",
        }
    }
}

impl fmt::Display for Failure {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(self.as_str())
    }
}

/// One provider's part in a message that failed.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Attempt {
    /// The provider's name.
    pub provider: String,
    /// What the provider answered, or why it couldn't be reached.
    pub reason: String,
    /// The kind of the reason.
    pub failure: Failure,
}

impl Attempt {
    pub(crate) fn new(provider: &str, error: &ProviderError) -> Self {
        Self {
            provider: provider.into(),
            reason: error.reason().into(),
            failure: error.failure(),
        }
    }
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
    /// The application's own [`FindAccounts`](crate::FindAccounts) couldn't read the accounts. No provider was asked, and it is
    /// safe to try again.
    Accounts(String),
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
        /// The kind of the reason.
        failure: Failure,
    },
}

impl Error {
    /// Whether the queue must not send the message again.
    pub fn is_permanent(&self) -> bool {
        !matches!(
            self,
            Self::Failed { recipient: false, .. } | Self::Template(_) | Self::Accounts(_) | Self::Request { .. }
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
            Self::Invalid(reason) | Self::Template(reason) | Self::Accounts(reason) => return f.write_str(reason),
            Self::Request { provider, reason, .. } => return write!(f, "{provider}: {reason}"),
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
