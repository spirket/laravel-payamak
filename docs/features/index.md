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

## Only at the provider

The providers have more than this. The package **doesn't** do what is in the next table, so use the provider's panel or its API for it. A — means that we didn't find it in the documentation that we read, so ask the provider before you rule it out.

| Provider | Delivery report | Credit | Received messages | Send later | Many numbers at once | Also |
| --- | --- | --- | --- | --- | --- | --- |
| `kavenegar` | ✓ | ✓ | ✓ | ✓ | ✓ | — |
| `smsir` | ✓ | ✓ | ✓ | ✓ | ✓ | — |
| `melipayamak` | ✓ | ✓ | ✓ | ✓ | ✓ | Calls from an audio file |
| `farapayamak` | ✓ | ✓ | ✓ | ✓ | ✓ | — |
| `farazsms` | ✓ | ✓ | ✓ | ✓ | ✓ | Calls from an audio file |
| `payamresan` | ✓ | ✓ | ✓ | ✓ | ✓ | — |
| `niksms` | ✓ | ✓ | ✓ | ✓ | ✓ | — |
| `ghasedak` | ✓ | ✓ | ✓ | ✓ | ✓ | — |
| `magfa` | ✓ | ✓ | ✓ | — | ✓ | — |
| `ippanel` | ✓ | ✓ | ✓ | ✓ | ✓ | — |
| `asanak` | ✓ | ✓ | ✓ | ✓ | ✓ | Calls from an audio file |
| `amoot` | ✓ | ✓ | ✓ | ✓ | ✓ | — |
| `msgway` | ✓ | ✓ | — | — | — | Messengers |
| `najva` | ✓ | ✓ | ✓ | ✓ | ✓ | Messengers, email, push |
| `mediana` | ✓ | — | ✓ | ✓ | ✓ | Messengers, email |
| `raygansms` | — | — | ✓ | ✓ | ✓ | Templates, with an access code |

We read the documentation in December 2026, and providers change it.

