use std::sync::LazyLock;

use laravel::http::client::{Client, PendingRequest, reqwest};
use laravel::time::ExactDuration;
use serde::Serialize;
use serde_json::{Map, Value};

use crate::ProviderError;
use crate::provider::from_status;

/// Follows no redirect, so a key reaches only the provider, and never sends a request twice.
static CLIENT: LazyLock<Client> = LazyLock::new(|| {
    Client::new().configure_transport(|transport| {
        transport
            .redirect(reqwest::redirect::Policy::none())
            .retry(reqwest::retry::never())
    })
});

/// One provider's account.
pub(crate) struct Api {
    pub url: String,
    pub username: String,
    pub key: String,
    pub sender: String,
    pub timeout: ExactDuration,
}

/// A provider's answer, with lowercase names.
pub(crate) struct Answer {
    pub status: u16,
    pub body: Value,
}

impl Api {
    pub fn post(&self, path: &str) -> PendingRequest {
        self.prepare(CLIENT.post(format!("{}{path}", self.url)))
    }

    pub fn get(&self, path: &str) -> PendingRequest {
        self.prepare(CLIENT.get(format!("{}{path}", self.url)))
    }

    fn prepare(&self, request: PendingRequest) -> PendingRequest {
        request.redact_url().accept_json().timeout(self.timeout)
    }

    pub async fn json(&self, path: &str, body: impl Serialize) -> Result<Answer, ProviderError> {
        read(self.post(path).json(body)).await
    }
}

/// Makes a request whose answer is XML with one value: `<string xmlns="...">123</string>`.
pub(crate) async fn read_xml(request: PendingRequest) -> Result<String, ProviderError> {
    let response = request.send().await?;
    let status = response.status().as_u16();
    let text = response.text();
    let value = text
        .split_once("<string")
        .and_then(|(_, rest)| rest.split_once('>'))
        .and_then(|(_, rest)| rest.split_once("</string>"))
        .map(|(value, _)| value.trim().to_owned());

    value.filter(|_| status == 200).ok_or_else(|| from_status(status))
}

pub(crate) async fn read(request: PendingRequest) -> Result<Answer, ProviderError> {
    let response = request.send().await?;
    let status = response.status().as_u16();

    match serde_json::from_slice::<Value>(response.bytes()) {
        Ok(body @ (Value::Object(_) | Value::Array(_))) => Ok(Answer {
            status,
            body: lowercase(body),
        }),
        _ => Err(from_status(status)),
    }
}

impl Answer {
    /// The error for an answer in a shape that this package doesn't know.
    pub fn unreadable(&self) -> ProviderError {
        from_status(self.status)
    }
}

fn lowercase(value: Value) -> Value {
    match value {
        Value::Object(fields) => {
            let fields = fields
                .into_iter()
                .map(|(name, value)| (name.to_ascii_lowercase(), lowercase(value)));

            Value::Object(fields.collect::<Map<_, _>>())
        }
        Value::Array(items) => Value::Array(items.into_iter().map(lowercase).collect()),
        value => value,
    }
}

/// Reads a string or a number, because the providers mix them.
pub(crate) fn scalar(value: &Value) -> String {
    match value {
        Value::String(text) => text.clone(),
        Value::Number(number) => number.to_string(),
        _ => String::new(),
    }
}

/// Describes a provider's own message and code.
pub(crate) fn answered(message: &str, code: i64) -> String {
    let mut message = message.split_whitespace().collect::<Vec<_>>().join(" ");
    if let Some((end, _)) = message.char_indices().nth(200) {
        message.truncate(end);
        message.push('…');
    }

    if message.is_empty() {
        format!("code {code}")
    } else {
        format!("{message} (code {code})")
    }
}

/// Reads a setting that was checked to be a number.
pub(crate) fn number(text: &str) -> i64 {
    text.parse().unwrap_or_default()
}
