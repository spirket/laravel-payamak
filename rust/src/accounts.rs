use std::pin::Pin;

use crate::Account;

/// Finds your accounts outside the settings, such as in a table that an admin can change. Add it with
/// [`PayamakServiceProvider::with_accounts`](crate::PayamakServiceProvider::with_accounts).
///
/// ```
/// use laravel_payamak::{Account, FindAccounts};
///
/// struct MyAccounts;
///
/// impl FindAccounts for MyAccounts {
///     async fn find(&self) -> laravel::Result<Vec<Account>> {
///         // Read them from your own table here.
///         Ok(vec![Account {
///             provider: "kavenegar".into(),
///             key: "the key".into(),
///             sender: "10004346".into(),
///             low_credit: Some(500_000),
///             ..Account::default()
///         }])
///     }
/// }
/// ```
pub trait FindAccounts: Send + Sync + 'static {
    /// Finds the accounts. The first one that is on sends the messages, and the others are its failover, in order. They take
    /// the place of the provider, the failover, and the accounts of [`PayamakConfig`](crate::PayamakConfig), which are used when
    /// it finds none. It is asked once for each message or question, and its answer isn't kept, so a change works at once in
    /// every process.
    fn find(&self) -> impl Future<Output = laravel::Result<Vec<Account>>> + Send;
}

type Finding<'a> = Pin<Box<dyn Future<Output = laravel::Result<Vec<Account>>> + Send + 'a>>;

/// A [`FindAccounts`] of any type.
pub(crate) trait AnyAccounts: Send + Sync {
    fn find_boxed(&self) -> Finding<'_>;
}

impl<T: FindAccounts> AnyAccounts for T {
    fn find_boxed(&self) -> Finding<'_> {
        Box::pin(self.find())
    }
}
