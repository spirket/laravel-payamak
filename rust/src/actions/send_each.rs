use std::collections::BTreeSet;

use super::send_message::{Sender, failure, plan};
use super::{Record, record_messages};
use crate::message::normalize;
use crate::payamak::{Options, Service};
use crate::{Attempt, Delivery, Error, Message, ProviderError, Receipt, SendResult};

/// One number of a text that goes to many.
struct Turn {
    id: u64,
    to: String,
    attempts: Vec<Attempt>,
    unconfirmed: bool,
    recipient: bool,
    receipt: Option<Receipt>,
}

/// Sends one text to many numbers. The next provider gets only the numbers that weren't sent.
pub(crate) async fn send_each(
    service: &Service,
    numbers: &[String],
    message: Message,
    options: &Options,
) -> Result<Vec<SendResult>, Error> {
    let config = service.config().await?;
    if message.template.is_some() || message.voice {
        return Err(Error::Invalid("only a text can go to many numbers".into()));
    }
    let mut turns = turns(numbers, message.id)?;
    let deliveries = plan(service, &config, &turns[0].to, &message, options).await?;
    let allow_duplicates = options.allow_duplicates.unwrap_or(config.allow_duplicates);

    let fake = service.fake();
    let sender = Sender {
        service,
        config: &config,
        message: &message,
        fake: fake.as_deref(),
    };
    let mut waiting: Vec<&mut Turn> = turns.iter_mut().collect();
    for (i, (name, delivery)) in deliveries.iter().enumerate() {
        waiting = send_all(&sender, name, delivery, waiting, allow_duplicates).await;
        let Some(last) = waiting.first().and_then(|turn| turn.attempts.last()) else {
            break;
        };
        if let Some((next, _)) = deliveries.get(i + 1) {
            tracing::warn!(provider = %name, reason = %last.reason, failure = %last.failure, numbers = waiting.len(), %next, "A provider didn't send a text to some numbers, so the next one gets them.");
        }
    }

    let mut results = Vec::with_capacity(turns.len());
    let mut records = Vec::with_capacity(turns.len());
    for turn in turns {
        let (result, attempts) = match turn.receipt {
            Some(receipt) => (Ok(receipt), turn.attempts),
            None => (
                Err(failure(turn.attempts, turn.unconfirmed, turn.recipient)),
                Vec::new(),
            ),
        };
        if fake.is_none() {
            records.push(Record {
                to: turn.to.clone(),
                message: Message {
                    id: turn.id,
                    ..message.clone()
                },
                result: result.clone(),
                attempts,
            });
        }
        results.push(SendResult { to: turn.to, result });
    }
    record_messages(&config, records).await;

    Ok(results)
}

/// Lists each number once, in order. The IDs count up from the message's.
fn turns(numbers: &[String], first_id: u64) -> Result<Vec<Turn>, Error> {
    let mut seen = BTreeSet::new();
    let mut turns = Vec::new();
    for (i, number) in numbers.iter().enumerate() {
        let to = normalize(number)
            .map_err(|_| Error::Invalid(format!("number {} of the list isn't an Iranian mobile number", i + 1)))?;
        if seen.insert(to.clone()) {
            turns.push(Turn {
                id: first_id + turns.len() as u64,
                to,
                attempts: Vec::new(),
                unconfirmed: false,
                recipient: false,
                receipt: None,
            });
        }
    }
    if turns.is_empty() {
        return Err(Error::Invalid("the text has no numbers to go to".into()));
    }

    Ok(turns)
}

/// Sends the text through one provider and returns the numbers for the next one. When the provider rejects a whole
/// request, the reason isn't in a number, so the rest of the numbers move on without another request.
async fn send_all<'a>(
    sender: &Sender<'_>,
    name: &str,
    delivery: &Delivery,
    mut turns: Vec<&'a mut Turn>,
    allow_duplicates: bool,
) -> Vec<&'a mut Turn> {
    let mut rejection = None;
    for group in turns.chunks_mut(sender.at_once(name)) {
        let results = match &rejection {
            Some(error) => vec![Err(ProviderError::clone(error)); group.len()],
            None => {
                let deliveries: Vec<Delivery> = group
                    .iter()
                    .map(|turn| Delivery {
                        id: turn.id,
                        to: turn.to.clone(),
                        ..delivery.clone()
                    })
                    .collect();

                sender.send_some(name, &deliveries).await
            }
        };
        if results
            .iter()
            .all(|result| matches!(result, Err(ProviderError::Rejected(..))))
        {
            rejection = results[0].clone().err();
        }
        for (turn, result) in group.iter_mut().zip(results) {
            turn.take(name, result);
        }
    }
    turns.retain(|turn| turn.receipt.is_none() && !turn.recipient && (!turn.unconfirmed || allow_duplicates));

    turns
}

impl Turn {
    /// Keeps what a provider answered.
    fn take(&mut self, provider: &str, result: Result<String, ProviderError>) {
        let error = match result {
            Ok(id) => {
                self.receipt = Some(Receipt {
                    provider: provider.into(),
                    id,
                });
                return;
            }
            Err(error) => error,
        };
        self.attempts.push(Attempt::new(provider, &error));
        match error {
            ProviderError::Rejected(..) => {}
            ProviderError::Refused(_) => self.recipient = true,
            ProviderError::Unknown(_) => self.unconfirmed = true,
        }
    }
}
