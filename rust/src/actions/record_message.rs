use laravel::db::{self, values};

use crate::{Attempt, Error, Message, MessageFailed, MessageSent, PayamakConfig, Receipt};

pub(crate) const TABLE: &str = "payamak_messages";

/// Stores the message and dispatches its event. The message is out by now, so a mistake here is only reported: an error
/// would make the queue send the message again. The attempts are the ones before the provider that sent it.
pub(crate) async fn record_message(
    config: &PayamakConfig,
    to: String,
    message: Message,
    result: &Result<Receipt, Error>,
    attempts: Vec<Attempt>,
) {
    if config.store
        && let Err(error) = store(&to, &message, result).await
    {
        laravel::report(error.context(
            "a text message couldn't be stored in payamak_messages. Run payamak:publish migrations and then migrate, or set PAYAMAK_STORE=false",
        ));
    }

    let dispatched = match result {
        Ok(receipt) => {
            MessageSent {
                to,
                message,
                receipt: receipt.clone(),
                attempts,
            }
            .dispatch()
            .await
        }
        Err(error) => {
            MessageFailed {
                to,
                message,
                error: error.clone(),
            }
            .dispatch()
            .await
        }
    };
    if let Err(error) = dispatched {
        laravel::report(error);
    }
}

/// Adds a row for the message. It has its own savepoint, so a mistake here doesn't break a transaction that the message
/// is sent in.
async fn store(to: &str, message: &Message, result: &Result<Receipt, Error>) -> laravel::Result<()> {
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
    let mut row = values! {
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

    if message.voice {
        row = row.set("voice", true);
    }

    db::transaction(async |_| {
        db::table(TABLE).insert(row).await?;

        Ok(())
    })
    .await
}
