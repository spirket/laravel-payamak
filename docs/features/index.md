# Features of each Iranian SMS provider

Text, templates, voice calls, delivery reports, and more: what the package supports with each of the 16 providers.

## Supported by the package

This table shows what you can do with each provider through the package. ✓ means that the package supports it, and — means that it doesn't.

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

- **Spaces in a template's value:** ✓ means that the provider's documentation has no rule against spaces. The other limits are in [Limits of template values](../templates/#values).
- **Finds a message after a lost answer:** when the provider's answer never arrives, the package can find out whether the message was sent. At Kavenegar this works for text and not for templates.

## Reports, credit, and more

These features are explained in [Reports, credit, and scheduling](../reports/index.md) and in [One text to many numbers](../send/#many).

| Provider | Delivery report | Credit | Received messages | Send later | Many at once |
| --- | --- | --- | --- | --- | --- |
| `kavenegar` | ✓ | ✓ In rials | ✓ | ✓ | ✓ Up to 200 |
| `smsir` | ✓ | ✓ | ✓ | ✓ From one hour on | ✓ Up to 100 |
| `melipayamak` | ✓ | ✓ In messages | — | — | — |
| `farapayamak` | ✓ | ✓ In messages | — | — | — |
| `farazsms` | ✓ | ✓ In rials | ✓ | — | — |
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

- **Delivery reports and received messages:** the package can't read an answer that the provider doesn't document. This is the case for delivery reports at Asanak, and for received messages at Melipayamak, Farapayamak, NikSMS, and Raygan SMS.
- **NikSMS and Amoot** document only a part of their answers. The rest comes from public code that uses them. NikSMS reports that a message was sent, but never that the phone received it.
- **Send later:** FarazSMS, Asanak, Amoot, and Mediana don't document the format or the time zone of the time, so the package doesn't schedule messages with them.
- **Many at once:** ✓ means that the numbers go in one request. With —, the package makes a request for each number, so [sending to many numbers](../send/#many) still works. Some of these providers accept several numbers, but give one ID for all of them, and a delivery report needs an ID for each number. MsgWay sends no text.

## Outside the package

For these features, use the provider's panel or its own API:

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

This information comes from the documentation of each provider in December 2026.

