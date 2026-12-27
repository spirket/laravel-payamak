use std::time::{Duration, Instant};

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

/// Stores messages and dispatches the event of each. They are out by now, so a mistake here is only reported: an error
/// would make the queue send them again.
pub(crate) struct Recorder {
    store: bool,
    waiting: Vec<Record>,
    /// When the first waiting message came.
    since: Instant,
    /// How many rows in a row weren't stored.
    failed: usize,
    /// How many rows weren't stored after the one that was reported, with the last error.
    unreported: usize,
    error: Option<laravel::Error>,
    reported: bool,
}

impl Recorder {
    pub fn new(config: &PayamakConfig) -> Self {
        Self {
            store: config.store,
            waiting: Vec::new(),
            since: Instant::now(),
            failed: 0,
            unreported: 0,
            error: None,
            reported: false,
        }
    }

    /// Keeps a message until there are a hundred, or a second has passed. A long list can stop in the middle, such as
    /// when a deploy kills the worker, and what was sent until then must be known.
    pub async fn add(&mut self, record: Record) {
        if self.waiting.is_empty() {
            self.since = Instant::now();
        }
        self.waiting.push(record);
        if self.waiting.len() == 100 || self.since.elapsed() >= Duration::from_secs(1) {
            self.flush().await;
        }
    }

    /// Records the messages that still wait.
    pub async fn finish(mut self) {
        self.flush().await;
        if let Some(error) = self.error.take() {
            report(&format!("{} more text messages", self.unreported), error);
        }
    }

    async fn flush(&mut self) {
        let records = std::mem::take(&mut self.waiting);
        if self.store && !records.is_empty() {
            self.store_all(&records).await;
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

    /// Stores the messages together, or one by one when the database refuses one of them. After three refused rows in a
    /// row, the table is the problem, so the rest aren't tried one by one. Only the first mistake has its own report.
    async fn store_all(&mut self, records: &[Record]) {
        let Err(error) = store(records).await else {
            self.failed = 0;
            return;
        };
        if records.len() == 1 {
            self.fail(error);
            return;
        }
        for (i, one) in records.chunks(1).enumerate() {
            if self.failed >= 3 {
                self.unreported += records.len() - i;
                self.error.get_or_insert(error);
                return;
            }
            match store(one).await {
                Ok(()) => self.failed = 0,
                Err(error) => self.fail(error),
            }
        }
    }

    fn fail(&mut self, error: laravel::Error) {
        self.failed += 1;
        if self.reported {
            self.unreported += 1;
            self.error = Some(error);
        } else {
            self.reported = true;
            report("a text message", error);
        }
    }
}

fn report(what: &str, error: laravel::Error) {
    laravel::report(error.context(format!(
        "{what} couldn't be stored in payamak_messages. Run payamak:publish migrations and then migrate, or set PAYAMAK_STORE=false",
    )));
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
