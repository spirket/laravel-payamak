use laravel::cache;
use laravel::console::{Console, clap};
use laravel::event::Event;
use laravel::time::ToSpan;

use crate::ask_provider::credit_in;
use crate::payamak::{Service, service};
use crate::providers::FAKE;
use crate::{Balance, Error, PayamakConfig, to_many};

/// What is left in your account at one provider.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ProviderCredit {
    /// The provider's name.
    pub provider: String,
    /// The credit, or [`Error::Invalid`] when this package can't ask the provider for it, or [`Error::Request`] when the
    /// provider didn't answer.
    pub result: Result<Balance, Error>,
    /// The account's [`Account::low_credit`](crate::Account::low_credit).
    pub limit: Option<u64>,
}

impl ProviderCredit {
    /// Whether the credit has reached the limit.
    pub fn is_low(&self) -> bool {
        self.low().is_some()
    }

    fn low(&self) -> Option<CreditLow> {
        let (Ok(balance), Some(limit)) = (&self.result, self.limit) else {
            return None;
        };

        (i128::from(balance.amount) <= i128::from(limit)).then(|| CreditLow {
            provider: self.provider.clone(),
            balance: balance.clone(),
            limit,
        })
    }
}

/// The event of an account whose credit reached its limit. It comes once, and again only after the credit was above the
/// limit in between. Listen to it to send a notification of your own.
#[derive(Clone, Debug, Event)]
pub struct CreditLow {
    /// The provider's name.
    pub provider: String,
    /// What is left.
    pub balance: Balance,
    /// The account's [`Account::low_credit`](crate::Account::low_credit).
    pub limit: u64,
}

/// Asks every provider with an account for its credit: the default one, the failover providers, and then the others that
/// have a key. A provider that can't be asked has an error, and the others still have their credit.
///
/// ```no_run
/// # async fn example() -> laravel::Result<()> {
/// for credit in laravel_payamak::credits().await? {
///     println!("{}: {:?}", credit.provider, credit.result);
/// }
/// # Ok(())
/// # }
/// ```
///
/// # Errors
///
/// Returns [`Error::Accounts`] or [`Error::Invalid`] when the application's own accounts can't be read or are wrong.
///
/// # Panics
///
/// Panics outside an application with [`PayamakServiceProvider`](crate::PayamakServiceProvider).
pub async fn credits() -> Result<Vec<ProviderCredit>, Error> {
    let service = service().await;
    let config = service.config().await?;

    Ok(credits_in(&service, &config, false).await)
}

/// Asks the accounts for their credit, or only those that have a limit.
async fn credits_in(service: &Service, config: &PayamakConfig, only_limited: bool) -> Vec<ProviderCredit> {
    let with_key = config.accounts.iter().filter(|(_, account)| !account.key.is_empty());
    let names = std::iter::once(&config.provider)
        .chain(&config.failover)
        .chain(with_key.map(|(name, _)| name));

    let mut credits: Vec<ProviderCredit> = Vec::new();
    for name in names {
        let limit = config.accounts.get(name).and_then(|account| account.low_credit);
        if name == FAKE || config.is_disabled(name) || only_limited && limit.is_none() {
            continue;
        }
        if credits.iter().any(|credit| credit.provider == *name) {
            continue;
        }
        credits.push(ProviderCredit {
            provider: name.clone(),
            result: credit_in(service, config, name).await,
            limit,
        });
    }

    credits
}

/// Tells about the accounts that have become low since the last check.
async fn alert(config: &PayamakConfig, credits: &[ProviderCredit]) -> laravel::Result<()> {
    for credit in credits {
        let provider = &credit.provider;
        if let Err(error) = &credit.result {
            let failure = match error {
                Error::Request { failure, .. } => Some(failure.as_str()),
                _ => None,
            };
            tracing::warn!(%provider, %error, failure, "A text message provider's credit couldn't be checked.");
            continue;
        }
        let key = format!("payamak:low-credit:{provider}");
        // Marks an alert whose text no number got yet, so the next check tries it again.
        let unsent = format!("payamak:low-credit-unsent:{provider}");
        let Some(low) = credit.low() else {
            cache::forget(&key).await?;
            cache::forget(&unsent).await?;
            continue;
        };
        let Balance { amount, unit } = low.balance.clone();
        // The mark goes away earlier when the credit is above the limit again.
        if cache::add(&key, true, 365.days()).await? {
            cache::put(&unsent, true, 365.days()).await?;
            if config.low_credit_log {
                tracing::warn!(%provider, credit = amount, %unit, limit = low.limit, "A text message provider's credit is low.");
            }
            if let Err(error) = low.dispatch().await {
                laravel::report(error);
            }
        }
        if cache::has(&unsent).await?
            && (config.low_credit_numbers.is_empty() || text(&config.low_credit_numbers, provider, amount, unit).await)
        {
            cache::forget(&unsent).await?;
        }
    }

    Ok(())
}

/// Says whether a number got the text, or may have got it.
async fn text(numbers: &[String], provider: &str, amount: i64, unit: &str) -> bool {
    let unit = match unit {
        "rial" => " ریال",
        "messages" => " پیامک",
        _ => "",
    };
    let text = format!("اعتبار پنل پیامک {provider} کم شده است: {amount}{unit}");
    let results = match to_many(numbers).send_each(text).await {
        Ok(results) => results.into_iter().map(|sent| sent.result).collect(),
        Err(error) => vec![Err(error)],
    };
    let mut got = false;
    for result in results {
        got |= matches!(result, Ok(_) | Err(Error::Unconfirmed { .. }));
        if let Err(error) = result {
            tracing::warn!(%provider, %error, "The text message about low credit wasn't sent to a number.");
        }
    }

    got
}

/// Show the credit of your text message providers.
#[derive(clap::Parser)]
#[command(name = "payamak:credit")]
pub(crate) struct ShowCredit {
    /// Check only the accounts with a `low_credit`, and send the alerts.
    #[arg(long)]
    alert: bool,
}

#[laravel::console::command]
impl ShowCredit {
    async fn handle(self, console: &mut Console) -> laravel::Result<()> {
        let service = service().await;
        let config = service.config().await?;
        let credits = credits_in(&service, &config, self.alert).await;
        if credits.is_empty() {
            let what = if self.alert { "a low_credit" } else { "an account" };
            console.info(format!("No text message provider has {what} in the settings."));
            return Ok(());
        }

        let rows = credits.iter().map(|credit| {
            let limit = credit.limit.map(|limit| limit.to_string()).unwrap_or_default();
            let (left, state) = match &credit.result {
                Ok(balance) => (
                    format!("{} {}", balance.amount, balance.unit).trim_end().to_owned(),
                    if credit.is_low() { "Low" } else { "OK" }.to_owned(),
                ),
                Err(error) => (String::new(), error.to_string()),
            };

            [credit.provider.clone(), left, limit, state]
        });
        console.table(["Provider", "Credit", "Alert at", "Status"], rows);
        if self.alert {
            alert(&config, &credits).await?;
        }

        Ok(())
    }
}
