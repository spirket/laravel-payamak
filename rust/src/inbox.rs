use std::fmt::Write;

use laravel::db::{self, FromRow, values};
use laravel::http::{IntoResponse, Response};
use laravel::time::Timestamp;
use laravel::view::Html;

use crate::{Error, Message, Receipt};

const TABLE: &str = "payamak_messages";

/// Adds a row for the message. It has its own savepoint, so a mistake here doesn't break a transaction that the message
/// is sent in.
pub(crate) async fn store(to: &str, message: &Message, result: &Result<Receipt, Error>) -> laravel::Result<()> {
    let status = match result {
        Ok(_) => "sent",
        Err(Error::Unconfirmed { .. }) => "unconfirmed",
        Err(_) => "failed",
    };
    let is_text = message.template.is_none();
    let vars = if message.vars.is_empty() {
        None
    } else {
        Some(serde_json::to_string(&message.vars)?)
    };
    let row = values! {
        to: to.to_owned(),
        text: is_text.then(|| message.text.clone()),
        template: message.template.clone(),
        vars: vars,
        status: status,
        provider: result.as_ref().ok().map(|receipt| receipt.provider.clone()),
        provider_id: result.as_ref().ok().map(|receipt| receipt.id.clone()),
        error: result.as_ref().err().map(ToString::to_string),
        created_at: laravel::now().timestamp(),
    };

    db::transaction(async |_| {
        db::table(TABLE).insert(row).await?;

        Ok(())
    })
    .await
}

#[derive(FromRow)]
struct Row {
    to: String,
    text: Option<String>,
    template: Option<String>,
    vars: Option<String>,
    status: String,
    provider: Option<String>,
    error: Option<String>,
    created_at: Timestamp,
}

/// The page at `/payamak`, which shows the newest stored messages.
///
/// # Errors
///
/// Returns an error when the messages can't be read.
pub async fn inbox() -> laravel::Result<Response> {
    let rows: Vec<Row> = db::table(TABLE).latest("id").limit(50).get().await?;
    let page = include_str!("inbox.html").replace("<!-- messages -->", &list(&rows));

    Ok(Html::raw(page).with_header("cache-control", "no-store").into_response())
}

fn list(rows: &[Row]) -> String {
    if rows.is_empty() {
        return r#"<p class="empty">No messages yet. They appear here when the application sends one.</p>"#.into();
    }

    let mut list = String::from("<ul>\n");
    for row in rows {
        let (to, status) = (escape(&row.to), escape(&row.status));
        let _ = write!(
            list,
            r#"<li><p class="about"><strong>{to}</strong><span class="{status}">{status}</span>"#
        );
        if let Some(provider) = &row.provider {
            let _ = write!(list, "<span>{}</span>", escape(provider));
        }
        let _ = write!(
            list,
            "<time>{} UTC</time></p>",
            row.created_at.strftime("%Y-%m-%d %H:%M:%S")
        );
        for text in [&row.text, &row.vars].into_iter().flatten() {
            let _ = write!(list, r#"<p class="text" dir="auto">{}</p>"#, escape(text));
        }
        if let Some(template) = &row.template {
            let _ = write!(list, "<p>Template <strong>{}</strong></p>", escape(template));
        }
        if let Some(error) = &row.error {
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
