use std::collections::BTreeMap;

use laravel::time::Timestamp;
use serde::{Deserialize, Serialize};

use crate::{Error, Template};

/// A text or a template. A notification sends one through [`Payamak`](crate::Payamak).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Message {
    /// The message's text. It is empty when the message has a template.
    pub text: String,
    /// The template's name in [`PayamakConfig::templates`](crate::PayamakConfig::templates).
    pub template: Option<String>,
    /// The values of the template's variables.
    pub vars: BTreeMap<String, String>,
    /// The first provider to try, in place of the default one.
    pub provider: Option<String>,
    /// Lets a provider recognize a message that it already got. A queued message keeps it.
    pub id: u64,
    /// Makes a voice call that reads the text or the template, in place of a text message. Providers without voice calls are
    /// skipped.
    #[serde(default)]
    pub voice: bool,
}

impl Message {
    /// A message with this text.
    pub fn text(text: impl Into<String>) -> Self {
        Self {
            text: text.into(),
            template: None,
            vars: BTreeMap::new(),
            provider: None,
            id: new_id(),
            voice: false,
        }
    }

    /// A message with a template and the values of its variables.
    pub fn template<K: Into<String>, V: ToString>(
        name: impl Into<String>,
        vars: impl IntoIterator<Item = (K, V)>,
    ) -> Self {
        Self {
            text: String::new(),
            template: Some(name.into()),
            vars: vars
                .into_iter()
                .map(|(name, value)| (name.into(), value.to_string()))
                .collect(),
            provider: None,
            id: new_id(),
            voice: false,
        }
    }

    /// A voice call that reads this text. Providers that can't make the call are skipped.
    pub fn call(text: impl Into<String>) -> Self {
        Self {
            voice: true,
            ..Self::text(text)
        }
    }

    /// A voice call that reads a template.
    pub fn call_template<K: Into<String>, V: ToString>(
        name: impl Into<String>,
        vars: impl IntoIterator<Item = (K, V)>,
    ) -> Self {
        Self {
            voice: true,
            ..Self::template(name, vars)
        }
    }

    /// Sends the message through this provider first. The failover providers still follow.
    #[must_use]
    pub fn via(mut self, provider: impl Into<String>) -> Self {
        self.provider = Some(provider.into());
        self
    }

    pub(crate) fn check(&self) -> Result<(), Error> {
        match &self.template {
            Some(name) if name.is_empty() => Err(Error::Invalid("the message has a template without a name".into())),
            None if self.text.trim().is_empty() => Err(Error::Invalid("the message has no text".into())),
            _ => Ok(()),
        }
    }
}

/// A number that every provider, and JavaScript, can hold.
fn new_id() -> u64 {
    let random = getrandom::u64().expect("the system should have random numbers");

    (random >> 11).max(1)
}

/// A message as one provider gets it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Delivery {
    /// Stays the same when a queued message is tried again.
    pub id: u64,
    /// The number, such as 09121234567.
    pub to: String,
    /// The message's text. It is empty when the message has a template.
    pub text: String,
    /// The template's own name or number at the provider.
    pub template: Option<String>,
    /// The template's values, in order.
    pub params: Vec<Param>,
    /// Whether this is a voice call.
    pub voice: bool,
    /// When the provider should send the message. There is none for now, and always for your own provider.
    pub at: Option<Timestamp>,
}

/// One value of a template.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Param {
    /// What the provider calls the value.
    pub name: String,
    /// The value.
    pub value: String,
}

impl Delivery {
    pub(crate) fn text(id: u64, to: &str, text: String) -> Self {
        Self {
            id,
            to: to.into(),
            text,
            template: None,
            params: Vec::new(),
            voice: false,
            at: None,
        }
    }

    pub(crate) fn values(&self) -> Vec<&str> {
        self.params.iter().map(|param| param.value.as_str()).collect()
    }
}

/// Makes one provider's version of a template.
pub(crate) fn fill(
    version: &Template,
    name: &str,
    provider: &str,
    positional: bool,
    message: &Message,
    to: &str,
) -> Result<Delivery, Error> {
    let vars = &message.vars;
    let missing = |variable: &str| Error::Invalid(format!("the template `{name}` needs the variable `{variable}`"));
    if !version.text.is_empty() {
        return Ok(Delivery::text(
            message.id,
            to,
            expand(&version.text, vars).map_err(|name| missing(&name))?,
        ));
    }

    let own_names: Vec<String>;
    let mut items = &version.params;
    if items.is_empty() {
        own_names = vars.keys().cloned().collect();
        items = &own_names;
        if positional && items.len() > 1 {
            return Err(Error::Invalid(format!(
                "the template `{name}` has {} variables, so list them in order in params for {provider}",
                items.len()
            )));
        }
    }
    let params = items
        .iter()
        .map(|item| {
            let (label, variable) = item.split_once('=').unwrap_or((item, item));
            let value = vars.get(variable).ok_or_else(|| missing(variable))?;

            Ok(Param {
                name: label.into(),
                value: value.clone(),
            })
        })
        .collect::<Result<_, Error>>()?;

    Ok(Delivery {
        id: message.id,
        to: to.into(),
        text: String::new(),
        template: Some(version.id.clone()),
        params,
        voice: false,
        at: None,
    })
}

/// Puts the variables in the text, once, so a value with braces stays as it is. The error is the name of a variable that
/// is missing.
fn expand(mut text: &str, vars: &BTreeMap<String, String>) -> Result<String, String> {
    let mut expanded = String::new();
    while let Some((before, rest)) = text.split_once('{') {
        let Some((name, after)) = rest.split_once('}') else {
            break;
        };
        expanded.push_str(before);
        expanded.push_str(vars.get(name).ok_or(name)?);
        text = after;
    }

    Ok(expanded + text)
}

/// Writes an Iranian mobile number as 09121234567.
pub(crate) fn normalize(number: &str) -> Result<String, Error> {
    let digits: String = number
        .chars()
        .filter(|c| {
            !matches!(
                c,
                ' ' | '-' | '.' | '(' | ')' | '\u{a0}' | '\u{200c}' | '\u{200e}' | '\u{200f}' | '\u{202a}'
                    ..='\u{202c}' | '\u{2066}' | '\u{2067}' | '\u{2069}'
            )
        })
        .map(|c| match c {
            '۰'..='۹' => char::from(b'0' + (u32::from(c) - u32::from('۰')) as u8),
            '٠'..='٩' => char::from(b'0' + (u32::from(c) - u32::from('٠')) as u8),
            _ => c,
        })
        .collect();
    let mobile = ["+98", "0098", "98", "0"]
        .iter()
        .find_map(|prefix| digits.strip_prefix(prefix).filter(|rest| rest.len() == 10))
        .unwrap_or(&digits);
    if mobile.len() != 10 || !mobile.starts_with('9') || !mobile.bytes().all(|byte| byte.is_ascii_digit()) {
        return Err(Error::Invalid(format!(
            "`{number}` isn't an Iranian mobile number, such as 09121234567"
        )));
    }

    Ok(format!("0{mobile}"))
}

#[cfg(test)]
mod tests {
    use super::normalize;

    #[test]
    fn numbers() {
        let contract: serde_json::Value = serde_json::from_str(include_str!("../testdata/cases.json")).unwrap();
        for (number, expected) in contract["numbers"]["valid"].as_object().unwrap() {
            assert_eq!(normalize(number).unwrap(), expected.as_str().unwrap());
        }
        for number in contract["numbers"]["invalid"].as_array().unwrap() {
            assert!(normalize(number.as_str().unwrap()).is_err(), "{number}");
        }
    }
}
