use std::collections::BTreeMap;
use std::fmt;
use std::sync::Arc;

use laravel::config::{Config, Env, Section};
use laravel::container::{Container, Registrar};
use laravel::foundation::ServiceProvider;
use laravel::time::ExactDuration;

use crate::Error;
use crate::accounts::{AnyAccounts, FindAccounts};
use crate::api::Api;
use crate::credits::ShowCredit;
use crate::message::normalize;
use crate::payamak::Service;
use crate::provider::{AnyProvider, Provider};
use crate::providers::{FAKE, Included, PROVIDERS, included};
use crate::publish::Publish;
use crate::templates::{AnyTemplates, FindTemplate};

/// The package's settings, which [`PayamakServiceProvider`] reads from the environment. To set them in code, change the
/// section in the application's `with_config`.
#[derive(Clone, PartialEq, Section)]
pub struct PayamakConfig {
    /// Who sends the messages: a provider from the guide, such as `kavenegar`, or one of your own. `fake` sends nothing,
    /// and writes messages to the log, and to the `payamak_messages` table when `store` is on.
    #[env("PAYAMAK_PROVIDER", default = "fake")]
    pub provider: String,
    /// The providers to try, in order, when the first one refuses a message or can't be reached. Failover is off when
    /// this is empty.
    #[env("PAYAMAK_FAILOVER", separator = ",")]
    pub failover: Vec<String>,
    /// Goes on to the next provider even when the message may have been sent already, so someone can get it twice. It
    /// suits login codes, where a second message is better than none.
    #[env("PAYAMAK_ALLOW_DUPLICATES", default = false)]
    pub allow_duplicates: bool,
    /// How long one request to a provider can take.
    #[env("PAYAMAK_TIMEOUT", seconds, default = 10)]
    pub timeout: ExactDuration,
    /// What the fake provider answers: `sent`, `failed`, or `unconfirmed`.
    #[env("PAYAMAK_FAKE_RESULT", default = "sent")]
    pub fake_result: String,
    /// Keeps every message and its result in the `payamak_messages` table, for [`inbox`](crate::inbox). The command
    /// `payamak:publish migrations` gives your application the table's migrations. The messages can have login codes.
    #[env("PAYAMAK_STORE", default = false)]
    pub store: bool,
    /// Writes a warning to the log when an account's credit reaches its [`Account::low_credit`].
    #[env("PAYAMAK_LOW_CREDIT_LOG", default = true)]
    pub low_credit_log: bool,
    /// The numbers that get a text message about it too. For another kind of notification, listen to
    /// [`CreditLow`](crate::CreditLow).
    #[env("PAYAMAK_LOW_CREDIT_NUMBERS", separator = ",")]
    pub low_credit_numbers: Vec<String>,
    /// The templates that you made in the providers' panels, by a name that you choose and then by provider.
    #[section(default = BTreeMap::new())]
    pub templates: BTreeMap<String, BTreeMap<String, Template>>,
    /// Your account at each provider, by the provider's name. They come from variables such as `KAVENEGAR_API_KEY` and
    /// `KAVENEGAR_SENDER`.
    #[section(default = BTreeMap::new())]
    pub accounts: BTreeMap<String, Account>,
    /// Whether the accounts are from [`FindAccounts`].
    #[section(default = false)]
    pub(crate) found: bool,
}

/// Leaves out the accounts, so a log never has a key.
impl fmt::Debug for PayamakConfig {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("PayamakConfig")
            .field("provider", &self.provider)
            .field("failover", &self.failover)
            .field("allow_duplicates", &self.allow_duplicates)
            .field("timeout", &self.timeout)
            .finish_non_exhaustive()
    }
}

/// An account at a provider.
#[derive(Clone, Default, PartialEq, Eq)]
pub struct Account {
    /// The provider's name. Only [`FindAccounts`] needs it.
    pub provider: String,
    /// Turns the account off. Messages skip it, also when the code names its provider, and [`status`](crate::status()) still
    /// works for what it sent.
    pub disabled: bool,
    /// The username, for the providers that also need one, such as Melipayamak. For Magfa it is the username and the domain,
    /// such as `user/domain`.
    pub username: String,
    /// The API key, or the password for the providers without one.
    pub key: String,
    /// The line that messages go out from. The guide says which providers need it, and which use a line of their own
    /// without it.
    pub sender: String,
    /// The credit that is low enough for an alert, in the unit of [`Balance`](crate::Balance). It comes from variables such as
    /// `KAVENEGAR_LOW_CREDIT`. With one, the schedule checks the credit every hour.
    pub low_credit: Option<u64>,
    /// Replaces the address of the provider's API, such as with its sandbox.
    pub url: String,
}

/// Leaves out the key and the username, so a log never has them.
impl fmt::Debug for Account {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("Account")
            .field("sender", &self.sender)
            .finish_non_exhaustive()
    }
}

/// One provider's version of a template.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Template {
    pub(crate) id: String,
    pub(crate) params: Vec<String>,
    pub(crate) text: String,
}

impl Template {
    /// The template's name, number, or code in the provider's panel.
    pub fn id(id: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            ..Self::default()
        }
    }

    /// Sends normal text in place of a template, with each variable in braces, such as `کد ورود: {code}`.
    pub fn text(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            ..Self::default()
        }
    }

    /// Lists the values that the provider gets, each as the name of a variable, such as `code`, or as `CODE=code` when the
    /// provider calls it something else. The guide says which providers go by the order. Without params, every variable goes
    /// under its own name.
    #[must_use]
    pub fn params<S: Into<String>>(mut self, params: impl IntoIterator<Item = S>) -> Self {
        self.params = params.into_iter().map(Into::into).collect();
        self
    }
}

impl PayamakConfig {
    /// The settings with the application's own accounts.
    pub(crate) fn with_accounts(mut self, service: &Service, accounts: Vec<Account>) -> Result<Self, Error> {
        self.found = true;
        self.provider = String::new();
        self.failover = Vec::new();
        self.accounts = BTreeMap::new();
        for mut account in accounts {
            let name = account.provider.clone();
            if name.is_empty() {
                return Err(Error::Invalid(
                    "one of the application's accounts has no provider".into(),
                ));
            }
            if !account.disabled && self.provider.is_empty() {
                self.provider.clone_from(&name);
            } else if !account.disabled {
                self.failover.push(name.clone());
            }
            // A table without a limit can have a zero.
            account.low_credit = account.low_credit.filter(|limit| *limit > 0);
            if self.accounts.insert(name.clone(), account).is_some() {
                return Err(Error::Invalid(format!(
                    "the application gave more than one account for {name}"
                )));
            }
        }
        self.check_accounts(service)?;

        Ok(self)
    }

    /// Whether the account is off. There is no provider when all of them are.
    pub(crate) fn is_disabled(&self, name: &str) -> bool {
        name.is_empty() || self.accounts.get(name).is_some_and(|account| account.disabled)
    }

    pub(crate) fn api(&self, provider: &Included, voice: bool) -> Api {
        let account = self.accounts.get(provider.name).cloned().unwrap_or_default();
        let url = if account.url.is_empty() {
            provider.call_url.filter(|_| voice).unwrap_or(provider.url)
        } else {
            &account.url
        };

        Api {
            url: url.trim_end_matches('/').into(),
            username: account.username,
            key: account.key,
            sender: account.sender,
            timeout: self.timeout,
        }
    }

    /// Finds settings that would stop messages later.
    fn check(&self, service: &Service) -> Result<(), Error> {
        let invalid = |reason: String| Err(Error::Invalid(reason));
        if self.timeout <= std::time::Duration::ZERO {
            return invalid("PAYAMAK_TIMEOUT must be 1 or more".into());
        }
        if !["sent", "failed", "unconfirmed"].contains(&self.fake_result.as_str()) {
            return invalid(format!(
                "PAYAMAK_FAKE_RESULT is `{}`, but it can only be sent, failed, or unconfirmed",
                self.fake_result
            ));
        }
        for name in service.custom.keys() {
            if name.is_empty() || name == FAKE || included(name).is_some() {
                return invalid(format!("your own provider can't have the name `{name}`"));
            }
        }
        self.check_accounts(service)?;
        if self.low_credit_numbers.iter().any(|number| normalize(number).is_err()) {
            return invalid("PAYAMAK_LOW_CREDIT_NUMBERS has something that isn't an Iranian mobile number".into());
        }
        for (name, versions) in &self.templates {
            for (provider, version) in versions {
                check_template(service, name, provider, version)?;
            }
        }

        Ok(())
    }

    /// Checks the accounts that messages go through.
    fn check_accounts(&self, service: &Service) -> Result<(), Error> {
        if !self.provider.is_empty() || !self.found {
            self.check_provider(service, &self.provider)?;
        }
        for name in &self.failover {
            if name == FAKE {
                return Err(Error::Invalid(
                    "failover can't use fake, because it sends nothing".into(),
                ));
            }
            self.check_provider(service, name)?;
        }
        for provider in &PROVIDERS {
            let account = self.accounts.get(provider.name).filter(|account| !account.disabled);
            let Some(limit) = account.and_then(|account| account.low_credit) else {
                continue;
            };
            if limit == 0 {
                let prefix = provider.name.to_uppercase();

                return Err(Error::Invalid(format!("{prefix}_LOW_CREDIT must be above 0")));
            }
            self.check_provider(service, provider.name)?;
        }

        Ok(())
    }

    pub(crate) fn check_provider(&self, service: &Service, name: &str) -> Result<(), Error> {
        if name == FAKE || service.custom.contains_key(name) {
            return Ok(());
        }
        let Some(provider) = included(name) else {
            let mut names: Vec<&str> = PROVIDERS.iter().map(|provider| provider.name).chain([FAKE]).collect();
            names.extend(service.custom.keys().map(String::as_str));
            names.sort_unstable();

            return Err(Error::Invalid(format!(
                "there is no text message provider `{name}`. The providers are {}",
                names.join(", ")
            )));
        };

        let api = self.api(provider, false);
        let prefix = name.to_uppercase();
        if api.key.is_empty() {
            return Err(Error::Invalid(if self.found {
                format!("the application's account for {name} needs a key")
            } else {
                format!("{name} needs {prefix}_{}", provider.key)
            }));
        }
        if provider.username && api.username.is_empty() {
            return Err(Error::Invalid(if self.found {
                format!("the application's account for {name} needs a username")
            } else {
                format!("{name} needs {prefix}_USERNAME")
            }));
        }
        if provider.numeric_sender && !api.sender.is_empty() && !is_number(&api.sender) {
            let what = if self.found {
                format!("the sender of {name}")
            } else {
                format!("{prefix}_SENDER")
            };

            return Err(Error::Invalid(format!(
                "{what} is `{}`, but it can only have digits",
                api.sender
            )));
        }

        Ok(())
    }
}

pub(crate) fn check_template(service: &Service, name: &str, provider: &str, version: &Template) -> Result<(), Error> {
    let included = included(provider);
    let reason = if included.is_none() && provider != FAKE && !service.custom.contains_key(provider) {
        format!("the template `{name}` is for `{provider}`, which isn't a provider")
    } else if version.id.is_empty() == version.text.is_empty() {
        format!("the template `{name}` needs either an id or a text for {provider}")
    } else if !version.id.is_empty() && included.is_some_and(|provider| !provider.templates) {
        format!("{provider} has no templates, so give the template `{name}` a text for it")
    } else if !version.text.is_empty() && included.is_some_and(|provider| !provider.texts) {
        format!("{provider} sends only templates, so give the template `{name}` an id for it")
    } else if !version.id.is_empty()
        && included.is_some_and(|provider| provider.numeric_templates)
        && !is_number(&version.id)
    {
        format!(
            "the template `{name}` has the id `{}` for {provider}, but it must be a number",
            version.id
        )
    } else {
        return Ok(());
    };

    Err(Error::Invalid(reason))
}

pub(crate) fn is_number(text: &str) -> bool {
    (1..=18).contains(&text.len()) && text.bytes().all(|byte| byte.is_ascii_digit())
}

/// Installs the package in a Laravel application:
///
/// ```
/// use laravel::Application;
/// use laravel_payamak::PayamakServiceProvider;
///
/// # fn configure() -> laravel::foundation::ApplicationBuilder {
/// Application::configure().with_providers(|providers| {
///     providers.add(PayamakServiceProvider::new());
/// })
/// # }
/// ```
#[derive(Default)]
pub struct PayamakServiceProvider {
    custom: BTreeMap<String, Arc<dyn AnyProvider>>,
    templates: Option<Arc<dyn AnyTemplates>>,
    accounts: Option<Arc<dyn AnyAccounts>>,
}

impl PayamakServiceProvider {
    /// The package with the included providers.
    pub fn new() -> Self {
        Self::default()
    }

    /// Adds a provider of your own. Failover, templates, and tests treat it like the included ones.
    #[must_use]
    pub fn with_provider(mut self, name: impl Into<String>, provider: impl Provider) -> Self {
        self.custom.insert(name.into(), Arc::new(provider));
        self
    }

    /// Finds templates outside the settings, such as in a table that an admin can change. It is asked before
    /// [`PayamakConfig::templates`].
    #[must_use]
    pub fn with_templates(mut self, templates: impl FindTemplate) -> Self {
        self.templates = Some(Arc::new(templates));
        self
    }

    /// Finds the accounts outside the settings, such as in a table that an admin can change. It is asked before
    /// [`PayamakConfig::accounts`].
    #[must_use]
    pub fn with_accounts(mut self, accounts: impl FindAccounts) -> Self {
        self.accounts = Some(Arc::new(accounts));
        self
    }
}

impl ServiceProvider for PayamakServiceProvider {
    fn config(&self, config: &mut Config, env: &Env) {
        config.discover(env!("CARGO_CRATE_NAME"), env);
        config.section_mut::<PayamakConfig>().accounts = PROVIDERS
            .iter()
            .map(|provider| {
                let prefix = provider.name.to_uppercase();
                let read = |name: &str| env.get::<String>(&format!("{prefix}_{name}")).unwrap_or_default();
                let account = Account {
                    provider: provider.name.to_owned(),
                    disabled: false,
                    username: if provider.username {
                        read("USERNAME")
                    } else {
                        String::new()
                    },
                    key: read(provider.key),
                    sender: read("SENDER"),
                    low_credit: env.get(&format!("{prefix}_LOW_CREDIT")),
                    url: String::new(),
                };

                (provider.name.to_owned(), account)
            })
            .collect();
    }

    fn register(&self, app: &mut Registrar) {
        app.instance(Service::new(
            self.custom.clone(),
            self.templates.clone(),
            self.accounts.clone(),
        ));
        app.commands().add::<ShowCredit>();
        app.commands().add::<Publish>();

        // The application's accounts are only read when the check runs.
        let config = app.config().section::<PayamakConfig>();
        let limits = config.accounts.values().any(|account| account.low_credit.is_some());
        let checks_credit = self.accounts.is_some() || limits;
        if checks_credit {
            app.schedule()
                .command("payamak:credit --alert")
                .hourly()
                .without_overlapping();
        }
    }

    async fn boot(&self, app: &Container) -> laravel::Result<()> {
        let service = app.resolve::<Service>().await?;
        laravel::config().section::<PayamakConfig>().check(&service)?;

        Ok(())
    }
}
