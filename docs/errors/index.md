# Handle SMS errors in Laravel

The three ways in which a message can fail, when it is safe to try again, and the code of each error.

A message can fail in three ways, and each one needs a different response:

- **Invalid:** the number, the text, or the template is wrong. No provider was asked.
- **Not sent:** no provider sent the message. The error has the reason of each provider, and it is safe to try again. If `recipient` is true, the number is the problem.
- **Unconfirmed:** a provider may have sent the message. If you try again, the person may get it twice.

```go
_, err := payamak.To(mobile).Send(ctx, text)
if _, ok := errors.AsType[*payamak.InvalidError](err); ok {
	// The number, the text, or the template is wrong. No provider was asked.
} else if failed, ok := errors.AsType[*payamak.FailedError](err); ok && failed.Recipient {
	// The number doesn't exist, or its owner blocked messages like this one.
} else if ok {
	// No provider sent it. failed.Attempts has each one's reason, and trying again is safe.
} else if _, ok := errors.AsType[*payamak.UnconfirmedError](err); ok {
	// A provider may have sent it. Trying again could send it twice.
}
```

```rust
use laravel_payamak::Error;

match laravel_payamak::to(mobile).send(text).await {
    Ok(receipt) => println!("sent by {}", receipt.provider),
    // The number, the text, or the template is wrong. No provider was asked.
    Err(Error::Invalid(reason)) => println!("{reason}"),
    // The number doesn't exist, or its owner blocked messages like this one.
    Err(Error::Failed { recipient: true, .. }) => println!("check the number"),
    // No provider sent it. Each attempt has a reason, and trying again is safe.
    Err(Error::Failed { attempts, .. }) => println!("{attempts:?}"),
    // A provider may have sent it. Trying again could send it twice.
    Err(error) => println!("{error}"),
}
```

```php
use Negahi\Payamak\Exceptions\InvalidMessage;
use Negahi\Payamak\Exceptions\SendFailed;
use Negahi\Payamak\Exceptions\SendUnconfirmed;

try {
    Payamak::to($mobile)->send($text);
} catch (InvalidMessage $e) {
    // The number, the text, or the template is wrong. No provider was asked.
} catch (SendFailed $e) {
    // No provider sent it. $e->attempts has each one's reason, and trying again is safe.
    // $e->recipient is true when the number doesn't exist or its owner blocked messages like this one.
} catch (SendUnconfirmed $e) {
    // A provider may have sent it. Trying again could send it twice.
}
```

A request can take up to 10 seconds, which you may change with `PAYAMAK_TIMEOUT`. With failover, each provider has its own 10 seconds. Queue the messages that a page doesn't need to wait for.

## Error codes

Each attempt has a `reason`, which is the provider's own text for a person to read. For your own texts and alerts, use its `failure`:

| Code | What happened |
| --- | --- |
| `unreachable` | The provider couldn't be reached, or it said that it is down or busy |
| `rate_limited` | Too many requests or messages for now |
| `no_credit` | The account doesn't have enough credit |
| `invalid_key` | The key, the username, or the password is wrong |
| `template_missing` | The provider doesn't have the template, or hasn't approved it |
| `refused` | The number is the problem |
| `no_answer` | The answer never came or can't be read, so the message may have been sent |
| `rejected` | Another reason, such as a wrong sender line. The `reason` says which |

For example, you may report an account that has no credit:

```go
for _, attempt := range failed.Attempts {
	if attempt.Failure == payamak.FailureNoCredit {
		slog.ErrorContext(ctx, "Charge the account.", "provider", attempt.Provider)
	}
}
```

```rust
for attempt in &attempts {
    if attempt.failure == Failure::NoCredit {
        println!("charge the account at {}", attempt.provider);
    }
    // attempt.failure.as_str() is "no_credit", such as for a key in your translations.
}
```

```php
use Negahi\Payamak\Failure;

foreach ($e->attempts as $attempt) {
    if ($attempt->failure === Failure::NoCredit) {
        Log::error('Charge the account.', ['provider' => $attempt->provider]);
    }
    // $attempt->failure->value is "no_credit", such as for a key in your translations.
}
```

The codes come from the documentation of each provider. If a provider has no separate code for a problem, such as an empty account, you get `rejected`.

When failover sends the message, you get no error. The [`MessageSent`](../events/index.md) event has the attempts that failed before it, so you can still find an account that ran out of credit.

