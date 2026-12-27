use std::collections::BTreeMap;
use std::pin::Pin;

use crate::Template;

/// Finds templates outside the settings, such as in a table that an admin can change. Add it with
/// [`PayamakServiceProvider::with_templates`](crate::PayamakServiceProvider::with_templates).
pub trait FindTemplate: Send + Sync + 'static {
    /// Finds a template by your name for it. It returns the versions by provider, as in
    /// [`PayamakConfig::templates`](crate::PayamakConfig::templates). It is asked for each message with a template, so cache its
    /// answer. When it is empty, the template comes from the settings.
    fn find(&self, name: &str) -> impl Future<Output = laravel::Result<BTreeMap<String, Template>>> + Send;
}

type Finding<'a> = Pin<Box<dyn Future<Output = laravel::Result<BTreeMap<String, Template>>> + Send + 'a>>;

/// A [`FindTemplate`] of any type.
pub(crate) trait AnyTemplates: Send + Sync {
    fn find_boxed<'a>(&'a self, name: &'a str) -> Finding<'a>;
}

impl<T: FindTemplate> AnyTemplates for T {
    fn find_boxed<'a>(&'a self, name: &'a str) -> Finding<'a> {
        Box::pin(self.find(name))
    }
}
