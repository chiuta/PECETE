// SPDX-License-Identifier: Apache-2.0
//! Server HTTP/1.1 minimal, doar pentru bucla locală (127.0.0.1). Fără dependențe, fără TLS, fără cereri externe.
use serde_json::Value;
use std::collections::HashMap;
use std::io::{Read, Write};
use std::net::TcpStream;
use std::time::Duration;

pub struct Req {
    pub method: String,
    pub path: String,
    pub query: HashMap<String, String>,
    pub headers: HashMap<String, String>,
    pub body: Vec<u8>,
}
impl Req {
    pub fn q(&self, k: &str) -> String {
        self.query.get(k).cloned().unwrap_or_default()
    }
    pub fn post(&self) -> bool {
        self.method == "POST"
    }
    pub fn h(&self, k: &str) -> &str {
        self.headers.get(k).map(|s| s.as_str()).unwrap_or("")
    }
    pub fn cookie(&self, name: &str) -> Option<String> {
        self.h("cookie")
            .split(';')
            .filter_map(|p| p.trim().split_once('='))
            .find(|(k, _)| *k == name)
            .map(|(_, v)| v.to_string())
    }
}

fn pct_decode(s: &str, plus: bool) -> String {
    let b = s.as_bytes();
    let mut o = Vec::with_capacity(b.len());
    let mut i = 0;
    while i < b.len() {
        match b[i] {
            b'+' if plus => {
                o.push(b' ');
                i += 1;
            }
            b'%' if i + 3 <= b.len() => {
                match std::str::from_utf8(&b[i + 1..i + 3])
                    .ok()
                    .and_then(|h| u8::from_str_radix(h, 16).ok())
                {
                    Some(v) => {
                        o.push(v);
                        i += 3;
                    }
                    None => {
                        o.push(b'%');
                        i += 1;
                    }
                }
            }
            c => {
                o.push(c);
                i += 1;
            }
        }
    }
    String::from_utf8_lossy(&o).to_string()
}

/// Poarta de acces: primește antetele (corpul încă necitit) și întoarce plafonul corpului sau o respingere (cod, mesaj).
pub type Gate<'a> = &'a dyn Fn(&Req) -> Result<usize, (u16, String)>;

fn bad(m: &str) -> (u16, String) {
    (400, m.to_string())
}

/// Citește o cerere în două faze: antete (analiză strictă), apoi poarta de acces, abia apoi corpul, cu termen total de 30 s.
pub fn read_request(s: &mut TcpStream, gate: Gate) -> Result<Req, (u16, String)> {
    let start = std::time::Instant::now();
    let left = || Duration::from_secs(30).saturating_sub(start.elapsed());
    let mut buf: Vec<u8> = Vec::new();
    let mut tmp = [0u8; 8192];
    let head_end = loop {
        if let Some(p) = buf.windows(4).position(|w| w == b"\r\n\r\n") {
            break p;
        }
        if buf.len() > 32768 {
            return Err((431, "antete prea mari".into()));
        }
        let l = left();
        if l.is_zero() {
            return Err((408, "timp depășit".into()));
        }
        let _ = s.set_read_timeout(Some(l));
        let n = s.read(&mut tmp).map_err(|e| (408, e.to_string()))?;
        if n == 0 {
            return Err(bad("conexiune închisă"));
        }
        buf.extend_from_slice(&tmp[..n]);
    };
    if head_end > 32768 {
        return Err((431, "antete prea mari".into()));
    }
    let head = std::str::from_utf8(&buf[..head_end])
        .map_err(|_| bad("antete invalide"))?
        .to_string();
    let mut lines = head.split("\r\n");
    let first = lines.next().unwrap_or("");
    let parts: Vec<&str> = first.split(' ').collect();
    if parts.len() != 3 || !(parts[2] == "HTTP/1.1" || parts[2] == "HTTP/1.0") {
        return Err(bad("cerere invalidă"));
    }
    let (method, target) = (parts[0].to_string(), parts[1].to_string());
    if !target.starts_with('/') || target.bytes().any(|c| c < 0x21 || c == 0x7f) {
        return Err(bad("adresă invalidă"));
    }
    let mut headers: HashMap<String, String> = HashMap::new();
    let mut n_h = 0;
    for l in lines {
        n_h += 1;
        if n_h > 100 {
            return Err((431, "prea multe antete".into()));
        }
        let Some((k, v)) = l.split_once(':') else {
            return Err(bad("antet invalid"));
        };
        if k.is_empty() || k.bytes().any(|c| c <= b' ' || c == 0x7f) {
            return Err(bad("nume de antet invalid"));
        }
        let k = k.to_lowercase();
        let v = v.trim().to_string();
        if k == "content-length" && headers.contains_key(&k) {
            return Err(bad("Content-Length dublat"));
        }
        if k == "host" && headers.contains_key(&k) {
            return Err(bad("Host dublat"));
        }
        headers.insert(k, v);
    }
    if headers.contains_key("transfer-encoding") {
        return Err(bad("Transfer-Encoding nu este acceptat"));
    }
    let len: usize = match headers.get("content-length") {
        None => 0,
        Some(v) => {
            if v.is_empty() || !v.bytes().all(|c| c.is_ascii_digit()) {
                return Err(bad("Content-Length invalid"));
            }
            v.parse().map_err(|_| bad("Content-Length invalid"))?
        }
    };
    let (path, qs) = match target.split_once('?') {
        Some((p, q)) => (p.to_string(), q.to_string()),
        None => (target.clone(), String::new()),
    };
    let mut query = HashMap::new();
    for kv in qs.split('&').filter(|x| !x.is_empty()) {
        let (k, v) = kv.split_once('=').unwrap_or((kv, ""));
        query
            .entry(pct_decode(k, true))
            .or_insert_with(|| pct_decode(v, true));
    }
    let mut req = Req {
        method,
        path: pct_decode(&path, false),
        query,
        headers,
        body: vec![],
    };
    let cap = gate(&req)?;
    if len > cap {
        return Err((413, "Cerere prea mare".into()));
    }
    let mut body = buf[head_end + 4..].to_vec();
    if body.len() > len {
        body.truncate(len);
    }
    while body.len() < len {
        let l = left();
        if l.is_zero() {
            return Err((408, "timp depășit".into()));
        }
        let _ = s.set_read_timeout(Some(l));
        let n = s.read(&mut tmp).map_err(|e| (408, e.to_string()))?;
        if n == 0 {
            return Err(bad("corp incomplet"));
        }
        body.extend_from_slice(&tmp[..n.min(len - body.len())]);
    }
    req.body = body;
    Ok(req)
}

pub struct Out {
    s: TcpStream,
    pub started: bool,
}
impl Out {
    pub fn new(s: TcpStream) -> Out {
        Out { s, started: false }
    }
    fn status_text(c: u16) -> &'static str {
        match c {
            200 => "OK",
            302 => "Found",
            400 => "Bad Request",
            408 => "Request Timeout",
            413 => "Payload Too Large",
            431 => "Request Header Fields Too Large",
            503 => "Service Unavailable",
            403 => "Forbidden",
            404 => "Not Found",
            405 => "Method Not Allowed",
            429 => "Too Many Requests",
            500 => "Internal Server Error",
            501 => "Not Implemented",
            502 => "Bad Gateway",
            _ => "OK",
        }
    }
    pub fn raw(&mut self, code: u16, headers: &[(&str, String)], body: &[u8]) {
        if self.started {
            return;
        }
        self.started = true;
        let mut h = format!(
            "HTTP/1.1 {code} {}\r\nconnection: close\r\ncontent-length: {}\r\n",
            Self::status_text(code),
            body.len()
        );
        for (k, v) in headers {
            h.push_str(&format!("{k}: {v}\r\n"));
        }
        h.push_str("\r\n");
        let _ = self.s.write_all(h.as_bytes());
        let _ = self.s.write_all(body);
        let _ = self.s.flush();
    }
    pub fn text(&mut self, code: u16, t: &str) {
        self.raw(
            code,
            &[("content-type", "text/plain; charset=utf-8".into())],
            t.as_bytes(),
        );
    }
    pub fn json(&mut self, code: u16, v: &Value) {
        if self.started {
            // fluxul a început: nu mai putem schimba antetele; trimitem eroarea ca ultimă linie
            let e = v["error"].as_str().unwrap_or("eroare");
            self.emit(&serde_json::json!({"error": e}));
            return;
        }
        self.raw(
            code,
            &[
                ("content-type", "application/json".into()),
                ("cache-control", "no-store".into()),
                ("x-content-type-options", "nosniff".into()),
            ],
            v.to_string().as_bytes(),
        );
    }
    /// Începe un răspuns NDJSON în flux.
    pub fn stream(&mut self) {
        if self.started {
            return;
        }
        self.started = true;
        let _ = self.s.write_all(b"HTTP/1.1 200 OK\r\nconnection: close\r\ncontent-type: application/x-ndjson\r\ncache-control: no-store\r\n\r\n");
        let _ = self.s.flush();
    }
    pub fn emit(&mut self, v: &Value) {
        let _ = self.s.write_all(format!("{v}\n").as_bytes());
        let _ = self.s.flush();
    }
}
