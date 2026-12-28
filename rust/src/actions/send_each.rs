use std::collections::BTreeSet;

use super::send_message::{Sender, failure, plan};
use super::{Record, Recorder};
use crate::message::normalize;
use crate::payamak::{Options, Service};
use crate::{Attempt, Delivery, Error, Failure, Message, ProviderError, Receipt, SendResult};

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
    let mut recorder = fake.is_none().then(|| Recorder::new(&config));
    let mut waiting: Vec<&mut Turn> = turns.iter_mut().collect();
    for (i, (name, delivery)) in deliveries.iter().enumerate() {
        let step = Step {
            name,
            delivery,
            allow_duplicates,
            is_last: i == deliveries.len() - 1,
        };
        waiting = send_all(&sender, &step, waiting, recorder.as_mut()).await;
        let Some(last) = waiting.first().and_then(|turn| turn.attempts.last()) else {
            break;
        };
        if let Some((next, _)) = deliveries.get(i + 1) {
            tracing::warn!(provider = %name, reason = %last.reason, failure = %last.failure, numbers = waiting.len(), %next, "A provider didn't send a text to some numbers, so the next one gets them.");
        }
    }

    if let Some(recorder) = recorder {
        recorder.finish().await;
    }

    Ok(turns
        .into_iter()
        .map(|turn| SendResult {
            result: turn.result(),
            to: turn.to,
        })
        .collect())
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

/// One provider's part in sending the text.
struct Step<'a> {
    name: &'a str,
    delivery: &'a Delivery,
    allow_duplicates: bool,
    is_last: bool,
}

/// Sends the text through one provider and returns the numbers for the next one. A number that has its last result goes to
/// the recorder. When the provider itself seems to be the problem, the rest of the numbers move on without a request.
async fn send_all<'a>(
    sender: &Sender<'_>,
    step: &Step<'_>,
    mut turns: Vec<&'a mut Turn>,
    mut recorder: Option<&mut Recorder>,
) -> Vec<&'a mut Turn> {
    let goes_on =
        |turn: &Turn| turn.receipt.is_none() && !turn.recipient && (!turn.unconfirmed || step.allow_duplicates);
    let mut streak = Streak::default();
    for group in turns.chunks_mut(sender.at_once(step.name)) {
        let results = match streak.untried() {
            Some(error) => vec![Err(error); group.len()],
            None => {
                let deliveries: Vec<Delivery> = group
                    .iter()
                    .map(|turn| Delivery {
                        id: turn.id,
                        to: turn.to.clone(),
                        ..step.delivery.clone()
                    })
                    .collect();
                let results = sender.send_some(step.name, &deliveries).await;
                streak.add(&results);

                results
            }
        };
        for (turn, result) in group.iter_mut().zip(results) {
            turn.take(step.name, result);
            if let Some(recorder) = recorder.as_mut()
                && (step.is_last || !goes_on(turn))
            {
                recorder.add(turn.record(sender.message)).await;
            }
        }
    }
    turns.retain(|turn| goes_on(turn));

    turns
}

/// Counts the requests in a row that failed in the same way for all their numbers.
#[derive(Default)]
struct Streak {
    last: Option<ProviderError>,
    count: usize,
}

impl Streak {
    fn add(&mut self, results: &[Result<String, ProviderError>]) {
        let Some(Err(first)) = results.first() else {
            *self = Self::default();
            return;
        };
        let is_same = |result: &Result<String, ProviderError>| matches!(result, Err(error) if !matches!(error, ProviderError::Refused(_)) && patience(error) == patience(first));
        if !results.iter().all(is_same) {
            *self = Self::default();
            return;
        }
        let goes_on = self.last.as_ref().is_some_and(|last| patience(last) == patience(first));
        self.count = if goes_on { self.count + 1 } else { 1 };
        self.last = Some(first.clone());
    }

    /// The error of the numbers that the provider doesn't get anymore. There is none while the provider is worth another
    /// request.
    fn untried(&self) -> Option<ProviderError> {
        let last = self.last.as_ref().filter(|last| self.count >= patience(last))?;
        if patience(last) == 1 {
            // The reason is the account's, so it is true for every number.
            return Some(last.clone());
        }
        // This number certainly wasn't sent, even when the answers for the others never came.
        let failure = match last {
            ProviderError::Unknown(_) => Failure::Unreachable,
            _ => last.failure(),
        };

        Some(ProviderError::Rejected(
            failure,
            format!(
                "not tried, because the provider failed for the numbers before this one: {}",
                last.reason()
            ),
        ))
    }
}

/// How many requests in a row can fail in this way before the provider is the problem, and not the numbers.
fn patience(error: &ProviderError) -> usize {
    match error.failure() {
        Failure::NoCredit | Failure::InvalidKey => 1,
        Failure::NoAnswer | Failure::Unreachable => 3,
        Failure::RateLimited => 5,
        // Some providers have one code for a number that they don't send to and for a line that is off.
        _ => 20,
    }
}

impl Turn {
    fn result(&self) -> Result<Receipt, Error> {
        match &self.receipt {
            Some(receipt) => Ok(receipt.clone()),
            None => Err(failure(self.attempts.clone(), self.unconfirmed, self.recipient)),
        }
    }

    fn record(&self, message: &Message) -> Record {
        let result = self.result();
        Record {
            to: self.to.clone(),
            message: Message {
                id: self.id,
                ..message.clone()
            },
            attempts: result.as_ref().map(|_| self.attempts.clone()).unwrap_or_default(),
            result,
        }
    }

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
