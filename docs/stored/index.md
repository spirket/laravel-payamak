# Keep the sent messages in the database

The table of the messages, and when a real provider's messages are kept too.

The fake provider's messages are kept in the `payamak_messages` table. To keep a real provider's messages too, as a report of what was sent, set `PAYAMAK_STORE=true`.

| Column | |
| --- | --- |
| `to` | The number |
| `text`, `template`, `vars` | What was sent |
| `voice` | Whether it was a voice call |
| `status` | `sent`, `failed`, or `unconfirmed` |
| `provider`, `provider_id` | Who sent it, and its number there |
| `error` | Why it failed |
| `created_at` | When, in UTC |

The table then has your users' numbers and login codes, so delete old rows on a schedule. `sent` means that the provider accepted the message, not that the phone got it.

