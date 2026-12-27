//! Tests testdata/cases.json, which the Go and PHP packages test too, on a server with real sockets.

use std::collections::BTreeMap;
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Duration;

use laravel::Application;
use laravel::time::Timestamp;
use laravel_payamak::{
    Attempt, Error, Message, PayamakConfig, PayamakServiceProvider, Receipt, Template, credit, received, status,
    to_many,
};
use serde_json::{Value, json};
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::Semaphore;

/// The addresses that the providers have without a setting.
const URLS: [(&str, &str); 16] = [
    ("kavenegar", "https://api.kavenegar.com/v1"),
    ("smsir", "https://api.sms.ir/v1"),
    ("melipayamak", "https://rest.payamak-panel.com/api/SendSMS"),
    ("farapayamak", "https://rest.payamak-panel.com/api/SendSMS"),
    ("farazsms", "https://api.iranpayamak.com/ws/v1"),
    ("payamresan", "https://www.payam-resan.com/uapi/v4"),
    ("niksms", "https://niksms.com/api/v2"),
    ("ghasedak", "https://gateway.ghasedak.me/rest/api/v1/WebService"),
    ("magfa", "https://sms.magfa.com/api/http/sms/v2"),
    ("ippanel", "https://edge.ippanel.com/v1"),
    ("asanak", "https://sms.asanak.ir/webservice/v2rest"),
    ("amoot", "https://portal.amootsms.com/rest"),
    ("msgway", "https://api.msgway.com"),
    ("najva", "https://sms.najva.com/v1"),
    ("mediana", "https://api.mediana.ir"),
    ("raygansms", "https://www.raygansms.com/api/smsAPI"),
];

fn text(value: &Value) -> String {
    value.as_str().unwrap_or_default().to_owned()
}

fn strings(value: &Value) -> Vec<String> {
    value.as_array().into_iter().flatten().map(text).collect()
}

struct Request {
    method: String,
    path: String,
    headers: BTreeMap<String, String>,
    body: Vec<u8>,
}

async fn read(stream: &mut TcpStream) -> Request {
    let mut bytes = Vec::new();
    let mut buffer = [0; 4096];
    loop {
        if let Some(end) = bytes.windows(4).position(|window| window == b"\r\n\r\n") {
            let head = String::from_utf8(bytes[..end].to_vec()).unwrap();
            let mut lines = head.split("\r\n");
            let mut line = lines.next().unwrap().split(' ').map(String::from);
            let (method, path) = (line.next().unwrap(), line.next().unwrap());
            let headers: BTreeMap<_, _> = lines
                .filter_map(|line| line.split_once(": "))
                .map(|(name, value)| (name.to_lowercase(), value.to_owned()))
                .collect();
            let length: usize = headers
                .get("content-length")
                .map_or(0, |length| length.parse().unwrap());
            if bytes.len() >= end + 4 + length {
                return Request {
                    method,
                    path,
                    headers,
                    body: bytes[end + 4..].to_vec(),
                };
            }
        }
        let count = stream.read(&mut buffer).await.unwrap();
        assert_ne!(count, 0, "the request ended early");
        bytes.extend_from_slice(&buffer[..count]);
    }
}

/// Reads a form or a query.
fn fields(encoded: &str) -> Value {
    let url = laravel::http::client::reqwest::Url::parse(&format!("http://localhost/?{encoded}")).unwrap();

    json!(url.query_pairs().into_owned().collect::<BTreeMap<String, String>>())
}

/// Compares each request with the case, and answers it.
async fn serve(listener: TcpListener, exchanges: Vec<Value>, voice: bool, served: Arc<AtomicUsize>) {
    let mut lost = Vec::new();
    loop {
        let (mut stream, _) = listener.accept().await.unwrap();
        let request = read(&mut stream).await;
        let exchange = &exchanges[served.fetch_add(1, Ordering::SeqCst)];

        assert_eq!(request.method, exchange["method"].as_str().unwrap_or("POST"));
        let (path, query) = request.path.split_once('?').unwrap_or((&request.path, ""));
        assert_eq!(
            fields(query),
            exchange["query"].as_object().map_or(json!({}), |query| json!(query))
        );
        let (name, path) = path[1..].split_once('/').unwrap();
        let url = match name {
            "melipayamak" if voice => "https://api.payamak-panel.com/post/Voice.asmx",
            "asanak" if voice => "https://callapi.asanak.com/v1",
            _ => URLS.iter().find(|(provider, _)| *provider == name).unwrap().1,
        };
        assert_eq!(format!("{url}/{path}"), text(&exchange["url"]));
        for (name, value) in exchange["headers"].as_object().into_iter().flatten() {
            assert_eq!(
                request.headers.get(&name.to_lowercase()),
                value.as_str().map(String::from).as_ref()
            );
        }
        if exchange["json"].is_null() {
            let form = exchange["form"].as_object().map_or(json!({}), |form| json!(form));
            assert_eq!(fields(std::str::from_utf8(&request.body).unwrap()), form);
        } else {
            assert_eq!(
                serde_json::from_slice::<Value>(&request.body).unwrap(),
                exchange["json"]
            );
        }

        if exchange["lost"] == true {
            lost.push(stream);
            continue;
        }
        let body = exchange["body"]
            .as_str()
            .map_or_else(|| exchange["body"].to_string(), String::from);
        let head = format!(
            "HTTP/1.1 {} Answer\r\ncontent-length: {}\r\nconnection: close\r\n\r\n",
            exchange["status"],
            body.len()
        );
        stream.write_all((head + &body).as_bytes()).await.unwrap();
    }
}

fn templates(value: &Value) -> BTreeMap<String, BTreeMap<String, Template>> {
    let versions = |versions: &Value| {
        let versions = versions.as_object().unwrap().iter().map(|(provider, version)| {
            let template = match version["text"].as_str() {
                Some(text) => Template::text(text),
                None => Template::id(text(&version["id"])).params(strings(&version["params"])),
            };

            (provider.clone(), template)
        });

        versions.collect()
    };

    value
        .as_object()
        .unwrap()
        .iter()
        .map(|(name, value)| (name.clone(), versions(value)))
        .collect()
}

fn attempts(value: &Value) -> Vec<Attempt> {
    let attempts = value.as_array().unwrap().iter();

    attempts
        .map(|attempt| Attempt {
            provider: text(&attempt["provider"]),
            reason: text(&attempt["reason"]),
        })
        .collect()
}

fn application(contract: &Value, case: &Value, server: &str, closed: &str) -> Application {
    let mut envs = vec![
        ("PAYAMAK_PROVIDER".to_owned(), text(&case["providers"][0])),
        (
            "PAYAMAK_FAILOVER".to_owned(),
            strings(&case["providers"])[1..].join(","),
        ),
        ("DATABASE_URL".to_owned(), "sqlite::memory:".to_owned()),
    ];
    for (name, account) in contract["accounts"].as_object().unwrap() {
        let has_password = ["niksms", "magfa", "asanak", "raygansms"].contains(&name.as_str());
        let key = if has_password { "PASSWORD" } else { "API_KEY" };
        for (field, variable) in [("username", "USERNAME"), ("key", key), ("sender", "SENDER")] {
            if let Some(value) = account[field].as_str() {
                envs.push((format!("{}_{variable}", name.to_uppercase()), value.to_owned()));
            }
        }
    }
    let unreachable = strings(&case["unreachable"]);
    let urls = URLS.map(|(name, _)| {
        let host = if unreachable.iter().any(|provider| provider == name) {
            closed
        } else {
            server
        };

        (name.to_owned(), format!("http://{host}/{name}"))
    });
    let templates = templates(&contract["templates"]);

    Application::configure()
        .for_testing(env!("CARGO_MANIFEST_DIR"))
        .with_envs(envs)
        .with_providers(|providers| {
            providers.add(PayamakServiceProvider::new());
        })
        .with_config(move |config, _| {
            let config = config.section_mut::<PayamakConfig>();
            config.timeout = Duration::from_millis(500).into();
            for (name, url) in &urls {
                config.accounts.get_mut(name).unwrap().url = url.clone();
            }
            config.templates = templates.clone();
        })
        .create()
}

/// Asks a question, and writes its answer as the cases do.
async fn answer(ask: &str, provider: &str, id: &str) -> Value {
    let receipt = Receipt {
        provider: provider.into(),
        id: id.into(),
    };
    let answer = match ask {
        "status" => status(&receipt)
            .await
            .map(|status| json!({ "status": format!("{status:?}").to_lowercase() })),
        "credit" => credit(provider).await.map(|balance| {
            let mut amount = json!(balance.amount);
            if balance.amount.fract() == 0.0 {
                amount = json!(balance.amount as i64);
            }

            json!({ "balance": { "amount": amount, "unit": balance.unit } })
        }),
        _ => received(provider).await.map(|messages| {
            let messages: Vec<Value> = messages
                .iter()
                .map(|message| {
                    json!({
                        "id": message.id,
                        "from": message.from,
                        "to": message.to,
                        "text": message.text,
                        "at": message.at.map(Timestamp::as_second),
                    })
                })
                .collect();

            json!({ "received": messages })
        }),
    };

    answer.unwrap_or_else(|error| match error {
        Error::Request { provider: name, reason } if name == provider => json!({ "error": reason }),
        error => panic!("{error}"),
    })
}

async fn test(contract: &Value, case: &Value) {
    let listener = TcpListener::bind("127.0.0.1:0").await.unwrap();
    let server = listener.local_addr().unwrap().to_string();
    let closed = TcpListener::bind("127.0.0.1:0")
        .await
        .unwrap()
        .local_addr()
        .unwrap()
        .to_string();
    let exchanges = case["exchanges"].as_array().unwrap().clone();
    let expected_requests = exchanges.len();
    let served = Arc::new(AtomicUsize::new(0));
    let serving = tokio::spawn(serve(listener, exchanges, case["voice"] == true, Arc::clone(&served)));

    let app = application(contract, case, &server, &closed);
    if let Some(ask) = case["ask"].as_str() {
        let provider = text(&case["providers"][0]);
        let answer = app
            .scope(async || answer(ask, &provider, &text(&case["id"])).await)
            .await;

        assert!(!serving.is_finished(), "a request was wrong");
        serving.abort();
        assert_eq!(answer, case["result"]);
        assert_eq!(
            served.load(Ordering::SeqCst),
            expected_requests,
            "the number of requests"
        );
        return;
    }
    let each = strings(&case["each"]);
    let results = app
        .scope(async || {
            let numbers = if each.is_empty() {
                vec![text(&contract["to"])]
            } else {
                each.clone()
            };
            let mut pending = to_many(numbers).allow_duplicates(case["allowDuplicates"] == true);
            if let Some(at) = case["at"].as_i64() {
                pending = pending.at(Timestamp::from_second(at).unwrap());
            }
            let vars = case["vars"]
                .as_object()
                .into_iter()
                .flatten()
                .map(|(name, value)| (name.clone(), text(value)));
            let mut message = match case["template"].as_str() {
                Some(name) => Message::template(name, vars),
                None => Message::text(text(&contract["text"])),
            };
            message.voice = case["voice"] == true;
            message.id = contract["id"].as_u64().unwrap();

            if each.is_empty() {
                return vec![pending.message(message).await];
            }
            let results = pending.message_each(message).await.unwrap();
            assert!(results.iter().map(|sent| &sent.to).eq(&each));

            results.into_iter().map(|sent| sent.result).collect()
        })
        .await;

    assert!(!serving.is_finished(), "a request was wrong");
    serving.abort();
    let expected: Vec<_> = if each.is_empty() {
        vec![outcome(&case["result"])]
    } else {
        case["result"]["each"].as_array().unwrap().iter().map(outcome).collect()
    };
    assert_eq!(results, expected);
    assert_eq!(
        served.load(Ordering::SeqCst),
        expected_requests,
        "the number of requests"
    );
}

fn outcome(expected: &Value) -> Result<Receipt, Error> {
    if expected["sent"].is_object() {
        Ok(Receipt {
            provider: text(&expected["sent"]["provider"]),
            id: text(&expected["sent"]["id"]),
        })
    } else if expected["failed"].is_array() {
        Err(Error::Failed {
            attempts: attempts(&expected["failed"]),
            recipient: expected["recipient"] == true,
        })
    } else {
        Err(Error::Unconfirmed {
            attempts: attempts(&expected["unconfirmed"]),
        })
    }
}

#[tokio::test(flavor = "multi_thread")]
async fn providers_and_failover() {
    let contract: Arc<Value> = Arc::new(serde_json::from_str(include_str!("../testdata/cases.json")).unwrap());
    let cases = contract["cases"].as_array().unwrap().clone();
    assert!(cases.len() > 50);
    // All of them at once could take longer than the timeout on a busy computer.
    let turns = Arc::new(Semaphore::new(24));
    let running: Vec<_> = cases
        .into_iter()
        .map(|case| {
            let (contract, turns) = (Arc::clone(&contract), Arc::clone(&turns));
            let name = text(&case["name"]);

            let test = async move {
                let _turn = turns.acquire().await.unwrap();
                test(&contract, &case).await;
            };
            (name, tokio::spawn(test))
        })
        .collect();

    let mut failed = Vec::new();
    for (name, case) in running {
        if case.await.is_err() {
            failed.push(name);
        }
    }
    assert!(failed.is_empty(), "these cases failed: {failed:#?}");
}

#[test]
fn the_shared_cases_are_the_same() {
    let shared = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../testdata/cases.json");

    assert_eq!(
        std::fs::read_to_string(shared).unwrap(),
        include_str!("../testdata/cases.json")
    );
}
