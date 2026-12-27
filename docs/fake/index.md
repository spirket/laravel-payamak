# A fake SMS provider for development

Nothing is sent during development, and every message goes to the log.

`PAYAMAK_PROVIDER=fake` is the default. It sends nothing and costs nothing. Every message goes to the log. Ask for a login code in your application, and read it there.

To read the messages in a page in place of the log, publish [the table, and the page](../stored/index.md) if you want ours.

See what your application does when a message fails:

```ini
# .env
PAYAMAK_FAKE_RESULT=failed        # no provider sent it
PAYAMAK_FAKE_RESULT=unconfirmed   # the answer never came
```

