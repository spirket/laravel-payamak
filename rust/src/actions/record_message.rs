use laravel::db::{self, Values, values};

use crate::{Attempt, Error, Message, MessageFailed, MessageSent, PayamakConfig, Receipt};

pub(crate) const TABLE: &str = "payamak_messages";

/// A message that was tried, with what became of it. The attempts are the ones before the provider that sent it.
pub(crate) struct Record {
    pub to: String,
    pub message: Message,
    pub result: Result<Receipt, Error>,
    pub attempts: Vec<Attempt>,
}

/// Stores the messages and dispatches the event of each. They are out by now, so a mistake here is only reported: an
/// error would make the queue send them again.
pub(crate) async fn record_messages(config: &PayamakConfig, records: Vec<Record>) {
    if config.store {
        for some in records.chunks(100) {
            let Err(error) = store(some).await else { continue };
            if some.len() == 1 {
                report(error);
                continue;
            }
            // One row that the database refuses must not lose the others.
            for one in some.chunks(1) {
                if let Err(error) = store(one).await {
                    report(error);
                }
            }
        }
    }

    for record in records {
        let Record {
            to,
            message,
            result,
            attempts,
        } = record;
        let dispatched = match result {
            Ok(receipt) => {
                MessageSent {
                    to,
                    message,
                    receipt,
                    attempts,
                }
                .dispatch()
                .await
            }
            Err(error) => MessageFailed { to, message, error }.dispatch().await,
        };
        if let Err(error) = dispatched {
            laravel::report(error);
        }
    }
}

fn report(error: laravel::Error) {
    laravel::report(error.context(
        "a text message couldn't be stored in payamak_messages. Run payamak:publish migrations and then migrate, or set PAYAMAK_STORE=false",
    ));
}

/// Adds a row for each message, in one query. It has its own savepoint, so a mistake here doesn't break a transaction
/// that the messages are sent in.
async fn store(records: &[Record]) -> laravel::Result<()> {
    let rows = records.iter().map(row).collect::<laravel::Result<Vec<Values>>>()?;

    db::transaction(async |_| {
        db::table(TABLE).insert(rows).await?;

        Ok(())
    })
    .await
}

fn row(record: &Record) -> laravel::Result<Values> {
    let Record {
        to, message, result, ..
    } = record;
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
        to: to.clone(),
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

    Ok(row)
}
