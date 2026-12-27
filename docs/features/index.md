# What each Iranian SMS provider can do

Text, templates, voice calls, and more: what the package does with each of the 16 providers, and what only the provider offers.

## Through this package

This is what the package can do with each provider. A ✓ means that it works through the package, and a — means that it doesn't.

| Provider | Text | Templates | Spaces in a template's value | Voice call | Finds a message after a lost answer |
| --- | --- | --- | --- | --- | --- |
| `kavenegar` | ✓ | ✓ | `token10`, `token20` | ✓ Any text, and templates | ✓ |
| `smsir` | ✓ | ✓ | ✓ | — | — |
| `melipayamak` | ✓ | ✓ | ✓ | ✓ Any text | — |
| `farapayamak` | ✓ | ✓ | ✓ | — | — |
| `farazsms` | ✓ | ✓ | ✓ | ✓ Only a code | ✓ |
| `payamresan` | ✓ | ✓ | ✓ | ✓ Only a code | ✓ |
| `niksms` | ✓ | — | — | — | — |
| `ghasedak` | ✓ | ✓ | ✓ | ✓ Any text, and templates | ✓ |
| `magfa` | ✓ | — | — | — | ✓ |
| `ippanel` | ✓ | ✓ | ✓ | ✓ Only a code | — |
| `asanak` | ✓ | ✓ | ✓ | ✓ Only a code | — |
| `amoot` | ✓ | ✓ | ✓ | — | — |
| `msgway` | — | ✓ | ✓ | ✓ Only templates | — |
| `najva` | ✓ | ✓ | `token10`, `token20` | — | — |
| `mediana` | ✓ | ✓ | ✓ | ✓ Only a code | — |
| `raygansms` | ✓ | — | — | — | — |

## Reading the table

- **Spaces in a template's value:** a ✓ means that we found no rule against spaces. The other limits are in [What a value can have](../templates/#values).
- **A message after a lost answer:** when an answer never comes, the package can find out whether the message was sent. For Kavenegar this works for text, and not for templates.

## Reports, credit, and more

This works through the package too. How to use it is in [Reports, credit, and sending later](../reports/index.md).

| Provider | Delivery report | Credit | Received messages | Send later | Many at once |
| --- | --- | --- | --- | --- | --- |
| `kavenegar` | ✓ | ✓ In rials | ✓ | ✓ | ✓ Up to 200 |
| `smsir` | ✓ | ✓ | ✓ | ✓ From one hour on | ✓ Up to 100 |
| `melipayamak` | ✓ | ✓ In messages | — | — | — |
| `farapayamak` | ✓ | ✓ In messages | — | — | — |
| `farazsms` | ✓ | ✓ In tomans | ✓ | — | — |
| `payamresan` | ✓ | ✓ In rials | ✓ | ✓ | ✓ Up to 99 |
| `niksms` | ✓ | ✓ In rials | — | — | — |
| `ghasedak` | ✓ | ✓ In rials | ✓ | ✓ | — |
| `magfa` | ✓ | ✓ | ✓ | — | ✓ Up to 100 |
| `ippanel` | ✓ | ✓ | ✓ | ✓ | — |
| `asanak` | — | ✓ In rials | — | — | ✓ Up to 100 |
| `amoot` | ✓ | ✓ In rials | ✓ | — | ✓ Up to 100 |
| `msgway` | ✓ | ✓ | — | — | — |
| `najva` | ✓ | ✓ | ✓ | ✓ | ✓ Up to 100 |
| `mediana` | ✓ | ✓ | ✓ | — | — |
| `raygansms` | ✓ | ✓ | — | ✓ | — |

- **Not shown by the provider:** Asanak's documentation doesn't show the answer for a delivery report, and the documentation of Melipayamak, Farapayamak, NikSMS, and Raygan SMS doesn't show it for received messages, so the package can't read them.
- **NikSMS and Amoot** don't show every answer either. We found the rest in public code that uses them, so [try them first](../live/index.md). NikSMS says that a message was sent, and never that the phone got it.
- **Sending later** needs a time that both sides read the same way. FarazSMS, Asanak, Amoot, and Mediana don't document the format or the time zone, so the package skips them.
- **Many at once:** the numbers go in one request. With a —, the package makes a request for each number, so [sending to many numbers](../send/#many) still works. Some of these providers can take many numbers too, but give one ID for all of them, and a delivery report needs one for each. MsgWay sends no text.

## Only at the provider

For these, use the provider's panel or its API:

| Provider | What the package doesn't do |
| --- | --- |
| `melipayamak` | Received messages, sending later, calls from an audio file |
| `farapayamak` | Received messages, sending later |
| `farazsms` | Sending later, calls from an audio file |
| `niksms` | Received messages, sending later |
| `asanak` | Delivery reports, received messages, sending later, calls from an audio file |
| `amoot` | Sending later |
| `msgway` | Messengers |
| `najva` | Messengers, email, push |
| `mediana` | Sending later, messengers, email |
| `raygansms` | Received messages, templates, with an access code |

We read the documentation in December 2026, and providers change it.

