# Good to know about Laravel Payamak

How each provider gets its key, and what stays out of the log.

- Melipayamak, Farapayamak, NikSMS, Asanak, and Payam Resan get the key in the request's body, Kavenegar gets it in the address, and Najva gets the key and the message in the address, because their APIs work that way. The package leaves them out of its errors and logs.

