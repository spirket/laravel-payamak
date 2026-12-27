<?php

return [

    // Who sends the messages: one of the accounts below, or a name that you gave to Payamak::extend(). "fake" sends
    // nothing, and writes messages to the log and to the inbox at /payamak.
    'provider' => env('PAYAMAK_PROVIDER', 'fake'),

    // The providers to try, in order, when the first one refuses a message or can't be reached: "smsir,melipayamak".
    // Failover is off when this is empty.
    'failover' => env('PAYAMAK_FAILOVER', ''),

    // Go on to the next provider even when the message may have been sent already, so someone can get it twice. It suits
    // login codes, where a second message is better than none.
    'allow_duplicates' => (bool) env('PAYAMAK_ALLOW_DUPLICATES', false),

    // How many seconds one request to a provider can take.
    'timeout' => (int) env('PAYAMAK_TIMEOUT', 10),

    // The templates that you made in the providers' panels, by a name that you choose and then by provider. "params" lists
    // the values that the provider gets, as the name of a variable or as "CODE=code" when the provider calls it something
    // else. "text" sends normal text in place of a template. To keep
    // templates in your database, see Payamak::findTemplatesUsing().
    'templates' => [
        // 'login' => [
        //     'kavenegar' => ['id' => 'login-code'],
        //     'smsir' => ['id' => '123456', 'params' => ['CODE=code']],
        //     'niksms' => ['text' => 'کد ورود: {code}'],
        // ],
    ],

    // Each account can also have a "url", which replaces the address of the provider's API, such as with its sandbox.
    'accounts' => [
        'kavenegar' => [
            'key' => env('KAVENEGAR_API_KEY'),
            'sender' => env('KAVENEGAR_SENDER'),
        ],
        'smsir' => [
            'key' => env('SMSIR_API_KEY'),
            'sender' => env('SMSIR_SENDER'),
        ],
        'melipayamak' => [
            'username' => env('MELIPAYAMAK_USERNAME'),
            'key' => env('MELIPAYAMAK_API_KEY'),
            'sender' => env('MELIPAYAMAK_SENDER'),
        ],
        'farapayamak' => [
            'username' => env('FARAPAYAMAK_USERNAME'),
            'key' => env('FARAPAYAMAK_API_KEY'),
            'sender' => env('FARAPAYAMAK_SENDER'),
        ],
        'farazsms' => [
            'key' => env('FARAZSMS_API_KEY'),
            'sender' => env('FARAZSMS_SENDER'),
        ],
        'payamresan' => [
            'key' => env('PAYAMRESAN_API_KEY'),
            'sender' => env('PAYAMRESAN_SENDER'),
        ],
        'niksms' => [
            'username' => env('NIKSMS_USERNAME'),
            'key' => env('NIKSMS_PASSWORD'),
            'sender' => env('NIKSMS_SENDER'),
        ],
        'ghasedak' => [
            'key' => env('GHASEDAK_API_KEY'),
            'sender' => env('GHASEDAK_SENDER'),
        ],
        'magfa' => [
            // The username and the domain: "user/domain".
            'username' => env('MAGFA_USERNAME'),
            'key' => env('MAGFA_PASSWORD'),
            'sender' => env('MAGFA_SENDER'),
        ],
        'ippanel' => [
            'key' => env('IPPANEL_API_KEY'),
            'sender' => env('IPPANEL_SENDER'),
        ],
        'asanak' => [
            'username' => env('ASANAK_USERNAME'),
            'key' => env('ASANAK_PASSWORD'),
            'sender' => env('ASANAK_SENDER'),
        ],
        'amoot' => [
            'key' => env('AMOOT_API_KEY'),
            'sender' => env('AMOOT_SENDER'),
        ],
        'msgway' => [
            'key' => env('MSGWAY_API_KEY'),
        ],
        'najva' => [
            'key' => env('NAJVA_API_KEY'),
            'sender' => env('NAJVA_SENDER'),
        ],
        'mediana' => [
            'key' => env('MEDIANA_API_KEY'),
            'sender' => env('MEDIANA_SENDER'),
        ],
        'raygansms' => [
            'username' => env('RAYGANSMS_USERNAME'),
            'key' => env('RAYGANSMS_PASSWORD'),
            'sender' => env('RAYGANSMS_SENDER'),
        ],
    ],

    // What the fake provider answers: sent, failed, or unconfirmed.
    'fake_result' => env('PAYAMAK_FAKE_RESULT', 'sent'),

    // Keep every message and its result in the payamak_messages table. Without a value, only the fake provider's are
    // kept, because messages can have login codes.
    'store' => env('PAYAMAK_STORE'),

    // Show the newest stored messages at /payamak to anyone who opens it. Without a value, it is on when APP_ENV is local.
    'inbox' => env('PAYAMAK_INBOX'),

];
