//! Xiaomi account login by link/QR code, used only to fetch the watch's Bluetooth key.
//! The user types the password on Xiaomi's own page; the session is never stored.
//! Protocol reference: huami-token (MIT), `huami_token/xiaomi.py` and `mi_crypto.py`.
use std::collections::BTreeMap;
use std::io::Read;
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use base64::{engine::general_purpose::STANDARD as B64, Engine};
use serde_json::{json, Value};
use sha1::Sha1;
use sha2::{Digest, Sha256};

use crate::protocol::crypto::parse_auth_key;

const ACCOUNT: &str = "https://account.xiaomi.com";
const SERVICE: &str = "miothealth";
const USER_AGENT: &str = "Android-12-9.8.348i-google-Pixel 4";
const DEVICES_PATH: &str = "/app/v1/source/get_source_list";
/// (host prefix, region tag): the account's data lives in only one of these.
const SERVERS: [(&str, &str); 10] = [
    ("", "us"), ("", "de"), ("", "sg"), ("", "ru"), ("de.", "de"),
    ("sg.", "sg"), ("us.", "us"), ("ru.", "ru"), ("i2.", "i2"), ("", "cn"),
];

#[derive(Debug, Clone, PartialEq)]
pub struct Watch {
    pub name: String,
    pub mac: String,
    pub key: String,
}

/// RC4 with the first 1024 bytes of the keystream discarded.
struct Rc4 {
    s: [u8; 256],
    i: u8,
    j: u8,
}

impl Rc4 {
    fn new(key: &[u8]) -> Self {
        let mut s: [u8; 256] = std::array::from_fn(|i| i as u8);
        let mut j = 0u8;
        for i in 0..256 {
            j = j.wrapping_add(s[i]).wrapping_add(key[i % key.len()]);
            s.swap(i, j as usize);
        }
        let mut rc4 = Rc4 { s, i: 0, j: 0 };
        rc4.apply(&mut [0; 1024]);
        rc4
    }

    fn apply(&mut self, data: &mut [u8]) {
        for byte in data {
            self.i = self.i.wrapping_add(1);
            self.j = self.j.wrapping_add(self.s[self.i as usize]);
            self.s.swap(self.i as usize, self.j as usize);
            let index = self.s[self.i as usize].wrapping_add(self.s[self.j as usize]);
            *byte ^= self.s[index as usize];
        }
    }
}

fn request_key(nonce: &str, ssecurity: &str) -> Result<Vec<u8>, String> {
    let decode = |text: &str| B64.decode(text).map_err(|_| "Resposta inválida da Xiaomi (base64).".to_string());
    let mut hash = Sha256::new();
    hash.update(decode(ssecurity)?);
    hash.update(decode(nonce)?);
    Ok(hash.finalize().to_vec())
}

fn signature(method: &str, path: &str, params: &BTreeMap<&str, String>, key: &[u8]) -> String {
    let mut parts = vec![method.to_string(), path.to_string()];
    parts.extend(params.iter().map(|(k, v)| format!("{k}={v}")));
    parts.push(B64.encode(key));
    B64.encode(Sha1::digest(parts.join("&").as_bytes()))
}

fn encrypt_request(method: &str, path: &str, data: &str, nonce: &str, ssecurity: &str) -> Result<Vec<(String, String)>, String> {
    let key = request_key(nonce, ssecurity)?;
    let mut params = BTreeMap::from([("data", data.to_string())]);
    params.insert("rc4_hash__", signature(method, path, &params, &key));
    // one keystream runs through all values, in name order
    let mut rc4 = Rc4::new(&key);
    for value in params.values_mut() {
        let mut bytes = std::mem::take(value).into_bytes();
        rc4.apply(&mut bytes);
        *value = B64.encode(bytes);
    }
    let sign = signature(method, path, &params, &key);
    let mut sent: Vec<(String, String)> = params.into_iter().map(|(k, v)| (k.to_string(), v)).collect();
    sent.push(("signature".into(), sign));
    sent.push(("_nonce".into(), nonce.into()));
    Ok(sent)
}

fn decrypt_response(body: &str, nonce: &str, ssecurity: &str) -> Result<String, String> {
    let invalid = || "Resposta inválida da Xiaomi.".to_string();
    let mut bytes = B64.decode(body.trim()).map_err(|_| invalid())?;
    Rc4::new(&request_key(nonce, ssecurity)?).apply(&mut bytes);
    String::from_utf8(bytes).map_err(|_| invalid())
}

fn client_sign(nonce: &str, ssecurity: &str) -> String {
    B64.encode(Sha1::digest(format!("nonce={nonce}&{ssecurity}").as_bytes()))
}

fn parse_account_json(text: &str) -> Result<Value, String> {
    serde_json::from_str(text.trim_start_matches("&&&START&&&")).map_err(|_| "Resposta inválida da conta Xiaomi.".into())
}

fn parse_watches(response: &Value) -> Vec<Watch> {
    let list = response["result"]["list"].as_array().map(Vec::as_slice).unwrap_or_default();
    list.iter()
        .filter_map(|device| {
            // `detail` arrives either as an object or as JSON text
            let detail = match &device["detail"] {
                Value::String(text) => serde_json::from_str(text).ok()?,
                other => other.clone(),
            };
            let key = ["auth_key", "encrypt_key"]
                .iter()
                .filter_map(|field| detail[*field].as_str())
                .find(|key| parse_auth_key(key).is_ok())?;
            Some(Watch {
                name: device["name"].as_str().unwrap_or("Relógio").trim().to_string(),
                mac: detail["mac"].as_str().unwrap_or_default().to_string(),
                key: key.to_string(),
            })
        })
        .collect()
}

/// Host part of a link; safe to log, unlike the query, which holds tickets.
fn host_of(url: &str) -> &str {
    url.split("://").nth(1).unwrap_or_default().split(['/', '?', '#']).next().unwrap_or_default()
}

fn is_xiaomi_url(url: &str) -> bool {
    if !url.starts_with("https://") {
        return false;
    }
    let host = host_of(url);
    // userinfo, ports and anything unusual are rejected
    host.chars().all(|c| c.is_ascii_alphanumeric() || c == '.' || c == '-')
        && (host.ends_with(".xiaomi.com") || host.ends_with(".mi.com"))
}

/// The fetched watch that corresponds to a Bluetooth device, if it can be told apart.
pub fn pick<'a>(watches: &'a [Watch], address: &str, name: &str) -> Option<&'a Watch> {
    let plain = |mac: &str| mac.chars().filter(char::is_ascii_hexdigit).collect::<String>().to_lowercase();
    if let Some(found) = watches.iter().find(|w| !w.mac.is_empty() && plain(&w.mac) == plain(address)) {
        return Some(found);
    }
    // Bluetooth names add a suffix to the model name ("Redmi Watch 5 Lite 1234")
    let mut same_name = watches.iter().filter(|w| !w.name.is_empty() && name.starts_with(&w.name));
    same_name.next().filter(|_| same_name.next().is_none())
}

fn random_hex() -> String {
    rand::random::<[u8; 16]>().iter().map(|b| format!("{b:02x}")).collect()
}

fn failed(error: ureq::Error) -> String {
    // the error text carries the URL, which holds login tickets
    match error {
        ureq::Error::Status(code, _) => format!("A Xiaomi respondeu com erro {code}."),
        ureq::Error::Transport(t) => format!("Sem comunicação com a Xiaomi ({}).", t.kind()),
    }
}

fn text(response: ureq::Response) -> Result<String, String> {
    let mut body = String::new();
    response.into_reader().take(4_000_000).read_to_string(&mut body).map_err(|e| e.to_string())?;
    Ok(body)
}

/// A login waiting for the user to authorize it on Xiaomi's page.
#[derive(Clone)]
pub struct Login {
    pub url: String,
    poll_url: String,
    deadline: Instant,
}

/// Asks Xiaomi for a login link.
pub fn start() -> Result<Login, String> {
    let agent = ureq::AgentBuilder::new().timeout(Duration::from_secs(30)).user_agent(USER_AGENT).build();
    let first = agent
        .get(&format!("{ACCOUNT}/pass/serviceLogin"))
        .query_pairs([("_json", "true"), ("sid", SERVICE), ("_locale", "en_US")])
        .set("Cookie", &format!("deviceId=an_{}", random_hex()))
        .call()
        .map_err(failed)?;
    let first = parse_account_json(&text(first)?)?;
    let millis = SystemTime::now().duration_since(UNIX_EPOCH).map_err(|e| e.to_string())?.as_millis().to_string();
    // no `_json` here: Xiaomi copies it into the link, which then shows raw JSON
    let mut request = agent.get(&format!("{ACCOUNT}/longPolling/loginUrl")).query_pairs([
        ("sid", SERVICE),
        ("_locale", "en_US"),
        ("_qrsize", "480"),
        ("serviceParam", ""),
        ("_dc", millis.as_str()),
    ]);
    for field in ["qs", "callback", "_sign"] {
        if let Some(value) = first[field].as_str() {
            request = request.query(field, value);
        }
    }
    let answer = parse_account_json(&text(request.call().map_err(failed)?)?)?;
    let (Some(url), Some(poll_url)) = (answer["loginUrl"].as_str(), answer["lp"].as_str()) else {
        return Err("A Xiaomi não devolveu um link de login.".into());
    };
    if !is_xiaomi_url(url) || !is_xiaomi_url(poll_url) {
        return Err("A Xiaomi devolveu um link inesperado.".into());
    }
    let seconds = answer["timeout"].as_u64().unwrap_or(300).min(600);
    Ok(Login { url: url.into(), poll_url: poll_url.into(), deadline: Instant::now() + Duration::from_secs(seconds) })
}

/// Opens the login page in the default browser.
pub fn open_in_browser(login: &Login) -> Result<(), String> {
    let status = std::process::Command::new("/usr/bin/open").arg(&login.url).status().map_err(|e| e.to_string())?;
    status.success().then_some(()).ok_or_else(|| "Não consegui abrir o navegador.".into())
}

/// Blocks until the user authorizes the login, then returns the account's watches.
pub fn finish(login: &Login, note: &dyn Fn(String)) -> Result<Vec<Watch>, String> {
    note("Aguardando a autorização na página da Xiaomi...".into());
    let mut last_problem = String::new();
    let answer = loop {
        let left = login.deadline.saturating_duration_since(Instant::now());
        if left.is_zero() {
            return Err("O link expirou sem autorização. Gere outro.".into());
        }
        let wait = left.max(Duration::from_secs(5));
        let response = ureq::get(&login.poll_url).set("User-Agent", USER_AGENT).timeout(wait).call();
        match response.map_err(failed).and_then(text).and_then(|body| parse_account_json(&body)) {
            Ok(answer) => break answer,
            Err(problem) => {
                if problem != last_problem {
                    note(format!("Ainda sem autorização: {problem}"));
                    last_problem = problem;
                }
                std::thread::sleep(Duration::from_secs(2));
            }
        }
    };
    // field names only: the values are secrets
    let fields: Vec<&str> = answer.as_object().map(|o| o.keys().map(String::as_str).collect()).unwrap_or_default();
    note(format!("Resposta do login (código {}), campos: {}", answer["code"], fields.join(", ")));
    let (Some(ssecurity), Some(location)) = (answer["ssecurity"].as_str(), answer["location"].as_str()) else {
        return Err("Login não concluído. Gere outro link.".into());
    };
    let mut url = location.to_string();
    let nonce = match &answer["nonce"] {
        Value::Number(n) => Some(n.to_string()),
        Value::String(s) => Some(s.clone()),
        _ => None,
    };
    let token = service_token(&mut url, nonce.map(|n| client_sign(&n, ssecurity)), note)?;
    note("Sessão aberta. Procurando o relógio...".into());
    let cookie = format!("cUserId={}; serviceToken={token}; locale=en_us", answer["cUserId"].as_str().unwrap_or_default());
    devices(&cookie, ssecurity, note)
}

/// Follows the redirects after login until the session cookie appears.
fn service_token(url: &mut String, sign: Option<String>, note: &dyn Fn(String)) -> Result<String, String> {
    let agent = ureq::AgentBuilder::new().timeout(Duration::from_secs(30)).redirects(0).user_agent(USER_AGENT).build();
    for step in 0..6 {
        if !is_xiaomi_url(url) {
            note(format!("Redirecionamento recusado: {}", host_of(url)));
            break;
        }
        let mut request = agent.get(url);
        if let (0, Some(sign)) = (step, &sign) {
            request = request.query("clientSign", sign);
        }
        let response = request.call().map_err(failed)?;
        note(format!("Abrindo sessão em {}: status {}", host_of(url), response.status()));
        let token = response.all("set-cookie").iter().find_map(|cookie| {
            let value = cookie.strip_prefix("serviceToken=")?.split(';').next()?.trim_matches('"');
            (!value.is_empty()).then(|| value.to_string())
        });
        if let Some(token) = token {
            return Ok(token);
        }
        match response.header("location") {
            Some(next) => *url = next.to_string(),
            None => break,
        }
    }
    Err("A Xiaomi não abriu a sessão. Gere outro link.".into())
}

fn devices(cookie: &str, ssecurity: &str, note: &dyn Fn(String)) -> Result<Vec<Watch>, String> {
    let data = json!({"page_size": 50, "status": 1}).to_string();
    let mut last_error = None;
    for (prefix, region) in SERVERS {
        let minutes = SystemTime::now().duration_since(UNIX_EPOCH).map_err(|e| e.to_string())?.as_secs() / 60;
        let mut nonce = rand::random::<[u8; 8]>().to_vec();
        nonce.extend((minutes as u32).to_be_bytes());
        let nonce = B64.encode(nonce);
        let form = encrypt_request("POST", DEVICES_PATH, &data, &nonce, ssecurity)?;
        let form: Vec<(&str, &str)> = form.iter().map(|(k, v)| (k.as_str(), v.as_str())).collect();
        let answer = ureq::post(&format!("https://{prefix}hlth.io.mi.com{DEVICES_PATH}"))
            .timeout(Duration::from_secs(20))
            .set("User-Agent", USER_AGENT)
            .set("region_tag", region)
            .set("Cookie", cookie)
            .send_form(&form)
            .map_err(failed)
            .and_then(text)
            .and_then(|body| decrypt_response(&body, &nonce, ssecurity))
            .and_then(|body| serde_json::from_str::<Value>(&body).map_err(|e| e.to_string()));
        match answer {
            Ok(answer) => {
                let watches = parse_watches(&answer);
                let count = answer["result"]["list"].as_array().map_or(0, Vec::len);
                note(format!(
                    "Servidor {prefix}hlth [{region}]: código {}, {count} aparelho(s), {} com chave",
                    answer["code"],
                    watches.len()
                ));
                if !watches.is_empty() {
                    return Ok(watches);
                }
            }
            Err(error) => {
                note(format!("Servidor {prefix}hlth [{region}]: {error}"));
                last_error = Some(error);
            }
        }
    }
    Err(last_error.unwrap_or_else(|| "Nenhum relógio com chave nesta conta. Ele está pareado no Mi Fitness?".into()))
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    // expected values produced by huami-token's mi_crypto.py
    const SECRET: &str = "AAECAwQFBgcICQoLDA0ODw==";
    const NONCE: &str = "ZGVmZ2hpamtsbW5v";
    const KEY: &str = "00112233445566778899aabbccddeeff";

    /// Talks to Xiaomi without any account: `cargo test --lib -- --ignored`.
    #[test]
    #[ignore = "usa a rede"]
    fn live_login_link_shows_a_web_page() {
        let login = start().unwrap();
        let page = ureq::get(&login.url).set("Accept", "text/html").call().unwrap();
        assert_eq!(page.content_type(), "text/html");
    }

    #[test]
    fn request_encryption_matches_reference() {
        let sent = encrypt_request("POST", "/app/v1/source/get_source_list", r#"{"page_size":50,"status":1}"#, NONCE, SECRET).unwrap();
        let expected = [
            ("data", "cBCdtoHCqjZeWzZ0C+BKEf794ugGQCHpa0Ob"),
            ("rc4_hash__", "NeDzOhMWwgGeIRKK0yZH+j1ztr3iIy+5vMOgSA=="),
            ("signature", "m4lAs+ZwLh/fD24ZGFpLmNdt8tw="),
            ("_nonce", NONCE),
        ];
        assert_eq!(sent, expected.map(|(k, v)| (k.to_string(), v.to_string())));
    }

    #[test]
    fn response_decryption_matches_reference() {
        let text = decrypt_response("cBCOuILC138HDXE7VKYJXLvrtLNQWjnpLA==\n", NONCE, SECRET).unwrap();
        assert_eq!(text, r#"{"code":0,"message":"ok"}"#);
        assert!(decrypt_response("<html>", NONCE, SECRET).is_err());
    }

    #[test]
    fn client_sign_matches_reference() {
        assert_eq!(client_sign("8274659102837465091", SECRET), "/sM+TwiXo9nYY4TjI8b8y0DS6OI=");
    }

    #[test]
    fn account_json_prefix_is_removed() {
        assert_eq!(parse_account_json("&&&START&&&{\"code\":0}").unwrap(), json!({"code": 0}));
        assert_eq!(parse_account_json("{\"code\":1}").unwrap(), json!({"code": 1}));
        assert!(parse_account_json("<script>").is_err());
    }

    #[test]
    fn watches_come_from_text_or_object_details() {
        let response = json!({"code": 0, "result": {"list": [
            {"name": " Redmi Watch 5 Lite ", "detail": json!({"auth_key": KEY, "mac": "AA:BB:CC:00:12:34"}).to_string()},
            {"name": "Band", "detail": {"encrypt_key": KEY}},
            {"name": "No key", "detail": {}},
            {"name": "Bad key", "detail": {"auth_key": "xyz"}},
        ]}});
        let watch = |name: &str, mac: &str| Watch { name: name.into(), mac: mac.into(), key: KEY.into() };
        assert_eq!(parse_watches(&response), vec![watch("Redmi Watch 5 Lite", "AA:BB:CC:00:12:34"), watch("Band", "")]);
        assert!(parse_watches(&json!({"code": 0, "result": {"list": null}})).is_empty());
    }

    #[test]
    fn only_https_xiaomi_links_are_accepted() {
        assert!(is_xiaomi_url("https://sgp.account.xiaomi.com/longPolling/login?ticket=a"));
        assert!(is_xiaomi_url("https://sts-hlth.io.mi.com/healthapp/sts?d=1"));
        for bad in [
            "http://account.xiaomi.com/a",
            "https://xiaomi.com.evil.example/a",
            "https://evilxiaomi.com/a",
            "https://evil.example/?u=.xiaomi.com",
            "https://account.xiaomi.com@evil.example/a",
            "file:///etc/passwd",
        ] {
            assert!(!is_xiaomi_url(bad), "{bad}");
        }
    }

    #[test]
    fn watch_is_picked_by_mac_then_by_unique_name() {
        let watch = |name: &str, mac: &str| Watch { name: name.into(), mac: mac.into(), key: KEY.into() };
        let list = [watch("Redmi Watch 5 Lite", "AA:BB:CC:00:00:01"), watch("Redmi Watch 5 Lite", "AA:BB:CC:00:12:34")];
        let name = "Redmi Watch 5 Lite 1234";
        assert_eq!(pick(&list, "aa-bb-cc-00-12-34", name), Some(&list[1]));
        // two watches with the same name and no matching address: refuse to guess
        assert_eq!(pick(&list, "11-22-33-44-55-66", name), None);
        let single = [watch("Redmi Watch 5 Lite", "")];
        assert_eq!(pick(&single, "aa-bb-cc-00-12-34", name), Some(&single[0]));
        assert_eq!(pick(&single, "aa-bb-cc-00-12-34", "Fone XYZ"), None);
    }
}
