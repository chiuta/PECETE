// SPDX-License-Identifier: Apache-2.0
//! Client HTTP minimal (HTTP și HTTPS, rustls). Folosit doar pentru ce cere utilizatorul: motorul de traducere,
//! citirea stării din magazine și notificările ntfy. Respectă HTTPS_PROXY din mediu; nu dezactivează niciodată verificarea TLS.
use serde_json::Value;
use std::time::Duration;

pub struct Resp {
    pub status: u16,
    pub text: String,
}
fn agent(timeout_s: u64, follow: bool) -> ureq::Agent {
    ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(timeout_s)))
        .http_status_as_error(false)
        .max_redirects(if follow { 5 } else { 0 })
        .max_redirects_will_error(false)
        .proxy(ureq::Proxy::try_from_env())
        .build()
        .into()
}
pub fn get(
    url: &str,
    headers: &[(&str, &str)],
    timeout_s: u64,
    follow: bool,
) -> Result<Resp, String> {
    let mut r = agent(timeout_s, follow).get(url);
    for (k, v) in headers {
        r = r.header(*k, *v);
    }
    let mut resp = r.call().map_err(|e| e.to_string())?;
    let status = resp.status().as_u16();
    Ok(Resp {
        status,
        text: resp.body_mut().read_to_string().unwrap_or_default(),
    })
}
pub fn send(
    method: &str,
    url: &str,
    headers: &[(&str, &str)],
    body: &str,
    timeout_s: u64,
) -> Result<Resp, String> {
    let ag = agent(timeout_s, true);
    let mut resp = match method {
        "DELETE" => {
            let mut r = ag.delete(url);
            for (k, v) in headers {
                r = r.header(*k, *v);
            }
            r.call()
        }
        _ => {
            let mut r = ag.post(url);
            for (k, v) in headers {
                r = r.header(*k, *v);
            }
            r.send(body.as_bytes())
        }
    }
    .map_err(|e| e.to_string())?;
    let status = resp.status().as_u16();
    Ok(Resp {
        status,
        text: resp.body_mut().read_to_string().unwrap_or_default(),
    })
}
pub fn post_json(
    url: &str,
    body: &Value,
    headers: &[(&str, &str)],
    timeout_s: u64,
) -> Result<Resp, String> {
    let mut h = vec![("content-type", "application/json")];
    h.extend_from_slice(headers);
    send("POST", url, &h, &body.to_string(), timeout_s)
}
/// (schemă, gazdă, port) dintr-o adresă; None dacă nu e http(s).
pub fn host_of(url: &str) -> Option<String> {
    let rest = url
        .strip_prefix("http://")
        .or_else(|| url.strip_prefix("https://"))?;
    let auth = rest.split(['/', '?', '#']).next()?;
    let auth = auth.rsplit('@').next()?;
    let host = if let Some(r) = auth.strip_prefix('[') {
        format!("[{}]", r.split(']').next()?)
    } else {
        auth.split(':').next()?.to_string()
    };
    if host.is_empty() {
        None
    } else {
        Some(host.to_lowercase())
    }
}
