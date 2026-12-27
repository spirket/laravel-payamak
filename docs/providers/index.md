# Iranian SMS providers for Laravel: Kavenegar, sms.ir, Melipayamak, and 13 more

The 16 providers, the variables that each one needs, and how each one takes templates.

## Variables of each provider

| Name | Variables | Templates |
| --- | --- | --- |
| `kavenegar` | `KAVENEGAR_API_KEY`, `KAVENEGAR_SENDER` (optional) | By name, up to five values |
| `smsir` | `SMSIR_API_KEY`, `SMSIR_SENDER` | By number |
| `melipayamak` | `MELIPAYAMAK_USERNAME`, `MELIPAYAMAK_API_KEY`, `MELIPAYAMAK_SENDER` | By number (`bodyId`) |
| `farapayamak` | `FARAPAYAMAK_USERNAME`, `FARAPAYAMAK_API_KEY`, `FARAPAYAMAK_SENDER` | By number (`bodyId`) |
| `farazsms` | `FARAZSMS_API_KEY`, `FARAZSMS_SENDER` | By code |
| `payamresan` | `PAYAMRESAN_API_KEY`, `PAYAMRESAN_SENDER` | By key |
| `niksms` | `NIKSMS_USERNAME`, `NIKSMS_PASSWORD`, `NIKSMS_SENDER` | None. Use a [text](../templates/index.md) |
| `ghasedak` | `GHASEDAK_API_KEY`, `GHASEDAK_SENDER` (optional) | By name |
| `magfa` | `MAGFA_USERNAME` (`username/domain`), `MAGFA_PASSWORD`, `MAGFA_SENDER` | None. Use a [text](../templates/index.md) |
| `ippanel` | `IPPANEL_API_KEY`, `IPPANEL_SENDER` (such as `+983000505`) | By code |
| `asanak` | `ASANAK_USERNAME`, `ASANAK_PASSWORD`, `ASANAK_SENDER` | By number |
| `amoot` | `AMOOT_API_KEY`, `AMOOT_SENDER` (`public` for the shared line) | By number |
| `msgway` | `MSGWAY_API_KEY` | By number. It sends only templates, and no text |
| `najva` | `NAJVA_API_KEY`, `NAJVA_SENDER` (optional for text) | By name, up to five values |
| `mediana` | `MEDIANA_API_KEY`, `MEDIANA_SENDER` (optional) | By code |
| `raygansms` | `RAYGANSMS_USERNAME`, `RAYGANSMS_PASSWORD`, `RAYGANSMS_SENDER` | None. Use a [text](../templates/index.md) |
| `fake` | None | Any |

## The sender line

The sender is your line's number. An application that sends only templates doesn't need one, except at FarazSMS, IPPanel, and Najva. Najva also needs your server's IP address in its panel. The application doesn't start, or in PHP doesn't send, when the chosen provider has no key.

## Using a sandbox

A provider's sandbox has another address:

```go
// bootstrap/app.go
// In Options:
Packages: []laravel.Package{
	payamak.New(func(cfg *payamak.Config) {
		cfg.Accounts[payamak.PayamResan].URL = "https://www.payam-resan.com/uapi/v4/sandbox"
	}),
},
```

```rust
// src/app.rs
use laravel_payamak::{PayamakConfig, PayamakServiceProvider};

Application::configure()
    .with_providers(|providers| {
        providers.add(PayamakServiceProvider::new());
    })
    .with_config(|config, _env| {
        let accounts = &mut config.section_mut::<PayamakConfig>().accounts;
        accounts.entry("payamresan".to_owned()).or_default().url = "https://www.payam-resan.com/uapi/v4/sandbox".to_owned();
    })
```

```php
// config/payamak.php
'accounts' => [
    'payamresan' => [
        // Keep the other lines.
        'url' => 'https://www.payam-resan.com/uapi/v4/sandbox',
    ],
],
```

