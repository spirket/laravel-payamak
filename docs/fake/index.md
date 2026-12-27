# A fake SMS provider for development

Send nothing during development, and read every message in the log.

`PAYAMAK_PROVIDER=fake` is the default. It sends nothing, costs nothing, and writes every message to the log. During development, ask for a login code in your application and read it in the log.

To read the messages in a page, publish [the table and the page](../stored/index.md).

You may also make the fake provider fail, to see what your application does:

```ini
# .env
PAYAMAK_FAKE_RESULT=failed        # no provider sent it
PAYAMAK_FAKE_RESULT=unconfirmed   # the answer never came
```

