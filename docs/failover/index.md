# SMS failover between providers

Let the next provider send a message when the first one can't, without sending it twice.

With failover, a second provider sends the message when the first one can't. It is off until you list the next providers:

```ini
# .env
PAYAMAK_PROVIDER=kavenegar
PAYAMAK_FAILOVER=smsir,melipayamak
```

Each message goes to Kavenegar first. What happens next depends on the answer:

| What happened | Example | What the package does |
| --- | --- | --- |
| The provider refused the message | No credit, wrong key, too many requests | Tries the next provider |
| The provider couldn't be reached | It is down, or its address isn't found | Tries the next provider |
| The number is the problem | Wrong number, blacklist | Stops, because no provider should send it |
| The answer never came | Timeout, HTTP 500 | Asks the provider about the message where it can. Otherwise it stops, so nobody gets the message twice |

After a lost answer, the package can find out what happened at five providers. Kavenegar (for text) and FarazSMS recognize a repeated message, and Payam Resan, Ghasedak, and Magfa have a request that finds it.

For a login code, two copies are better than none. You may allow duplicates for one message, as in the last line of this example, or for every message with `PAYAMAK_ALLOW_DUPLICATES=true`:

```go
payamak.To(mobile).Via(payamak.SMSIR).Send(ctx, text)                          // sms.ir first
payamak.To(mobile).Failover(payamak.SMSIR, payamak.NikSMS).Send(ctx, text)     // then these two
payamak.To(mobile).Failover().Send(ctx, text)                                  // no failover
payamak.To(mobile).AllowDuplicates(true).Template(ctx, "login", vars)          // go on after a lost answer too
```

```rust
use laravel_payamak::to;

to(mobile).via("smsir").send(text).await?;                               // sms.ir first
to(mobile).failover(["smsir", "niksms"]).send(text).await?;              // then these two
to(mobile).without_failover().send(text).await?;                         // no failover
to(mobile).allow_duplicates(true).template("login", vars).await?;        // go on after a lost answer too
```

```php
Payamak::to($mobile)->via('smsir')->send($text);                      // sms.ir first
Payamak::to($mobile)->failover('smsir', 'niksms')->send($text);       // then these two
Payamak::to($mobile)->failover()->send($text);                        // no failover
Payamak::to($mobile)->allowDuplicates()->template('login', $vars);    // go on after a lost answer too
```

A template goes only through the providers that have a version of it, so define one for each failover provider. The log has a warning for each provider that fails, with the reason and [the error code](../errors/#codes), but without the number.

