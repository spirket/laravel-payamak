# Good to know about Laravel Payamak

What the package doesn't do, and how each provider gets its key.

- One message goes to one number. For many numbers, queue a notification for each.
- The package doesn't read your credit or delivery reports, and doesn't make voice calls.
- Melipayamak, Farapayamak, NikSMS, Asanak, and Payam Resan get the key in the request's body, Kavenegar gets it in the address, and Najva gets the key and the message in the address, because their APIs work that way. The package leaves them out of its errors and logs.

