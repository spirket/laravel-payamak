use std::fmt::Write;

use laravel::http::{IntoResponse, Response};
use laravel::view::Html;

use crate::queries::{StoredMessage, latest_messages};

/// The page at `/payamak`, which shows the newest stored messages.
///
/// # Errors
///
/// Returns an error when the messages can't be read.
pub async fn inbox() -> laravel::Result<Response> {
    let page = include_str!("inbox.html").replace("<!-- messages -->", &list(&latest_messages(50).await?));

    Ok(Html::raw(page).with_header("cache-control", "no-store").into_response())
}

fn list(messages: &[StoredMessage]) -> String {
    if messages.is_empty() {
        return r#"<p class="empty">No messages yet. They appear here when the application sends one.</p>"#.into();
    }

    let mut list = String::from("<ul>\n");
    for message in messages {
        let (to, status) = (escape(&message.to), escape(&message.status));
        let _ = write!(
            list,
            r#"<li><p class="about"><strong>{to}</strong><span class="{status}">{status}</span>"#
        );
        if let Some(provider) = &message.provider {
            let _ = write!(list, "<span>{}</span>", escape(provider));
        }
        if message.voice {
            list.push_str("<span>voice call</span>");
        }
        let _ = write!(
            list,
            "<time>{} UTC</time></p>",
            message.created_at.strftime("%Y-%m-%d %H:%M:%S")
        );
        for text in [&message.text, &message.vars].into_iter().flatten() {
            let _ = write!(list, r#"<p class="text" dir="auto">{}</p>"#, escape(text));
        }
        if let Some(template) = &message.template {
            let _ = write!(list, "<p>Template <strong>{}</strong></p>", escape(template));
        }
        if let Some(error) = &message.error {
            let _ = write!(list, r#"<p class="failed">{}</p>"#, escape(error));
        }
        list.push_str("</li>\n");
    }

    list + "</ul>"
}

fn escape(text: &str) -> String {
    text.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}
