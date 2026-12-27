# A fake SMS provider for development

Nothing is sent during development, and a page at /payamak shows every message.

`PAYAMAK_PROVIDER=fake` is the default. It sends nothing and costs nothing. Every message goes to the log, and to a page at **`/payamak`**, which updates by itself. Ask for a login code in your application, and read it there.

The page is on only when `APP_ENV=local`. It has no login, so anyone who can open the application can read the codes. To see it somewhere else, such as a staging server that only your team can reach, set `PAYAMAK_INBOX=true`.

See what your application does when a message fails:

```ini
# .env
PAYAMAK_FAKE_RESULT=failed        # no provider sent it
PAYAMAK_FAKE_RESULT=unconfirmed   # the answer never came
```

