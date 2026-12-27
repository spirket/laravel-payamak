use laravel::http::{IntoResponse, Json, Response};
use serde_json::{Value, json};

use crate::queries::{StoredMessage, latest_messages};

/// Answers with the newest stored messages in JSON. The package adds no route for it, so your application chooses the address
/// and who can open it: the messages can have login codes.
///
/// ```
/// # use laravel::Application;
/// # fn configure() -> laravel::foundation::ApplicationBuilder {
/// Application::configure().with_routing(|routing, _| {
///     routing.web(|route| {
///         route.get("/payamak", laravel_payamak::inbox);
///     });
/// })
/// # }
/// ```
///
/// # Errors
///
/// Returns an error when the messages can't be read.
pub async fn inbox() -> laravel::Result<Response> {
    let messages: Vec<Value> = latest_messages(50).await?.iter().map(describe).collect();
    let mut response = Json(json!({ "data": messages })).into_response();
    response
        .headers_mut()
        .insert("cache-control", "no-store".parse().expect("the header is valid"));

    Ok(response)
}

fn describe(message: &StoredMessage) -> Value {
    let vars = message.vars.as_deref();

    json!({
        "id": message.id,
        "to": message.to,
        "text": message.text,
        "template": message.template,
        "vars": vars.and_then(|vars| serde_json::from_str::<Value>(vars).ok()),
        "voice": message.voice,
        "status": message.status,
        "provider": message.provider,
        "provider_id": message.provider_id,
        "error": message.error,
        "created_at": message.created_at.strftime("%Y-%m-%dT%H:%M:%SZ").to_string(),
    })
}
