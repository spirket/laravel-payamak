# Security notes for Laravel Payamak

What the package keeps out of its logs, how each provider receives your key, and how to report a vulnerability.

- The errors and the logs of the package never have your keys or the number of the recipient. The exception is the `fake` provider, which writes the message to the log.
- Some providers take the key in an unusual place. Kavenegar takes it in the URL, and Najva takes both the key and the message there. Melipayamak, Farapayamak, NikSMS, Asanak, and Payam Resan take it in the body of the request. If a proxy of yours logs outgoing requests, exclude these addresses.
- To report a vulnerability, see [SECURITY.md](https://github.com/spirket/laravel-payamak/blob/main/SECURITY.md).

