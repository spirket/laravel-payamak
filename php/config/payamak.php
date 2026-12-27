<?php

return [

    // The settings here are used when the application has none of its own. To keep the accounts in your database, where an
    // admin can change them, see Payamak::accountsUsing().

    // Who sends the messages: one of the accounts below, or a name that you gave to Payamak::extend(). "fake" sends
    // nothing, and writes messages to the log.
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
    // "low_credit" is the credit that is low enough for an alert, in the unit of Payamak::credit(), which is rials for
    // money. Alerts are off without it.
    'accounts' => [
        'kavenegar' => [
            'key' => env('KAVENEGAR_API_KEY'),
            'sender' => env('KAVENEGAR_SENDER'),
            'low_credit' => env('KAVENEGAR_LOW_CREDIT'),
        ],
        'smsir' => [
            'key' => env('SMSIR_API_KEY'),
            'sender' => env('SMSIR_SENDER'),
            'low_credit' => env('SMSIR_LOW_CREDIT'),
        ],
        'melipayamak' => [
            'username' => env('MELIPAYAMAK_USERNAME'),
            'key' => env('MELIPAYAMAK_API_KEY'),
            'sender' => env('MELIPAYAMAK_SENDER'),
            'low_credit' => env('MELIPAYAMAK_LOW_CREDIT'),
        ],
        'farapayamak' => [
            'username' => env('FARAPAYAMAK_USERNAME'),
            'key' => env('FARAPAYAMAK_API_KEY'),
            'sender' => env('FARAPAYAMAK_SENDER'),
            'low_credit' => env('FARAPAYAMAK_LOW_CREDIT'),
        ],
        'farazsms' => [
            'key' => env('FARAZSMS_API_KEY'),
            'sender' => env('FARAZSMS_SENDER'),
            'low_credit' => env('FARAZSMS_LOW_CREDIT'),
        ],
        'payamresan' => [
            'key' => env('PAYAMRESAN_API_KEY'),
            'sender' => env('PAYAMRESAN_SENDER'),
            'low_credit' => env('PAYAMRESAN_LOW_CREDIT'),
        ],
        'niksms' => [
            'username' => env('NIKSMS_USERNAME'),
            'key' => env('NIKSMS_PASSWORD'),
            'sender' => env('NIKSMS_SENDER'),
            'low_credit' => env('NIKSMS_LOW_CREDIT'),
        ],
        'ghasedak' => [
            'key' => env('GHASEDAK_API_KEY'),
            'sender' => env('GHASEDAK_SENDER'),
            'low_credit' => env('GHASEDAK_LOW_CREDIT'),
        ],
        'magfa' => [
            // The username and the domain: "user/domain".
            'username' => env('MAGFA_USERNAME'),
            'key' => env('MAGFA_PASSWORD'),
            'sender' => env('MAGFA_SENDER'),
            'low_credit' => env('MAGFA_LOW_CREDIT'),
        ],
        'ippanel' => [
            'key' => env('IPPANEL_API_KEY'),
            'sender' => env('IPPANEL_SENDER'),
            'low_credit' => env('IPPANEL_LOW_CREDIT'),
        ],
        'asanak' => [
            'username' => env('ASANAK_USERNAME'),
            'key' => env('ASANAK_PASSWORD'),
            'sender' => env('ASANAK_SENDER'),
            'low_credit' => env('ASANAK_LOW_CREDIT'),
        ],
        'amoot' => [
            'key' => env('AMOOT_API_KEY'),
            'sender' => env('AMOOT_SENDER'),
            'low_credit' => env('AMOOT_LOW_CREDIT'),
        ],
        'msgway' => [
            'key' => env('MSGWAY_API_KEY'),
            'low_credit' => env('MSGWAY_LOW_CREDIT'),
        ],
        'najva' => [
            'key' => env('NAJVA_API_KEY'),
            'sender' => env('NAJVA_SENDER'),
            'low_credit' => env('NAJVA_LOW_CREDIT'),
        ],
        'mediana' => [
            'key' => env('MEDIANA_API_KEY'),
            'sender' => env('MEDIANA_SENDER'),
            'low_credit' => env('MEDIANA_LOW_CREDIT'),
        ],
        'raygansms' => [
            'username' => env('RAYGANSMS_USERNAME'),
            'key' => env('RAYGANSMS_PASSWORD'),
            'sender' => env('RAYGANSMS_SENDER'),
            'low_credit' => env('RAYGANSMS_LOW_CREDIT'),
        ],
    ],

    // Write a warning to the log when an account's credit reaches its "low_credit".
    'low_credit_log' => (bool) env('PAYAMAK_LOW_CREDIT_LOG', true),

    // Who gets a text message about it: "09121234567,09351234567". For another kind of notification, listen to the event
    // Negahi\Payamak\Events\CreditLow.
    'low_credit_numbers' => env('PAYAMAK_LOW_CREDIT_NUMBERS', ''),

    // What the fake provider answers: sent, failed, or unconfirmed.
    'fake_result' => env('PAYAMAK_FAKE_RESULT', 'sent'),

    // Keep every message and its result in the payamak_messages table, for a report or the inbox. First publish the migrations
    // with the tag payamak-migrations and run them. Messages can have login codes.
    'store' => (bool) env('PAYAMAK_STORE', false),

];
