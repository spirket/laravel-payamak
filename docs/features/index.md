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

| Provider | Delivery report | Credit | Received messages | Send later |
| --- | --- | --- | --- | --- |
| `kavenegar` | ✓ | ✓ In rials | ✓ | ✓ |
| `smsir` | ✓ | ✓ | ✓ | ✓ From one hour on |
| `melipayamak` | ✓ | ✓ In messages | — | — |
| `farapayamak` | ✓ | ✓ In messages | — | — |
| `farazsms` | ✓ | ✓ In tomans | ✓ | — |
| `payamresan` | ✓ | ✓ In rials | ✓ | ✓ |
| `niksms` | — | — | — | — |
| `ghasedak` | ✓ | ✓ In rials | ✓ | ✓ |
| `magfa` | ✓ | ✓ | ✓ | — |
| `ippanel` | ✓ | ✓ | ✓ | ✓ |
| `asanak` | — | ✓ In rials | — | — |
| `amoot` | — | — | — | — |
| `msgway` | ✓ | ✓ | — | — |
| `najva` | ✓ | ✓ | ✓ | ✓ |
| `mediana` | ✓ | ✓ | ✓ | — |
| `raygansms` | ✓ | ✓ | — | ✓ |

- **NikSMS and Amoot** have all of these, but their documentation doesn't show the answers, so the package can't read them. The same is true of Asanak's delivery reports, and of received messages at Melipayamak, Farapayamak, and Raygan SMS.
- **Sending later** needs a time that both sides read the same way. FarazSMS, Asanak, Amoot, and Mediana don't document the format or the time zone, so the package skips them.

## Only at the provider

For these, use the provider's panel or its API:

| Provider | What the package doesn't do |
| --- | --- |
| `melipayamak` | Received messages, sending later, calls from an audio file |
| `farapayamak` | Received messages, sending later |
| `farazsms` | Sending later, calls from an audio file |
| `niksms` | Delivery reports, credit, received messages, sending later |
| `asanak` | Delivery reports, received messages, sending later, calls from an audio file |
| `amoot` | Delivery reports, credit, received messages, sending later |
| `msgway` | Messengers |
| `najva` | Messengers, email, push |
| `mediana` | Sending later, messengers, email |
| `raygansms` | Received messages, templates, with an access code |

Every provider except MsgWay can also send one text to many numbers in one request. The package sends to one number at a time.

We read the documentation in December 2026, and providers change it.

