# Before you go live with a provider

The tests used no real account, so send one message through each provider first.

1. Set the real provider, and send one message to your own phone, as text and with each template.
2. Do the same with each failover provider, with `Via`, `via`, or `->via()`, and with a voice call if you use them.
3. If a provider answers something that this package doesn't know, [open an issue](https://github.com/spirket/laravel-payamak/issues) with the answer, without your key.

NikSMS and Amoot are the least certain: NikSMS doesn't document the exact shape of its answer, and Amoot doesn't list its errors. An answer that the package can't read counts as unconfirmed, not as sent.

