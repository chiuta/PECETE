// SPDX-License-Identifier: Apache-2.0
//! Server HTTP/1.1 minimal, doar pentru bucla locală (127.0.0.1). Fără dependențe, fără TLS, fără cereri externe.
use serde_json::Value;
use std::collections::HashMap;
use std::io::{Read, Write};
use std::net::TcpStream;
use std::time::Duration;

pub struct Req { pub method: String, pub path: String, pub query: HashMap<String, String>, pub headers: HashMap<String, String>, pub body: Vec<u8> }
impl Req {
    pub fn q(&self, k: &str) -> String { self.query.get(k).cloned().unwrap_or_default() }
    pub fn post(&self) -> bool { self.method == "POST" }
    pub fn h(&self, k: &str) -> &str { self.headers.get(k).map(|s| s.as_str()).unwrap_or("") }
    pub fn cookie(&self, name: &str) -> Option<String> {
        self.h("cookie").split(';').filter_map(|p| p.trim().split_once('=')).find(|(k, _)| *k == name).map(|(_, v)| v.to_string())
    }
}

fn pct_decode(s: &str) -> String {
    let b = s.as_bytes(); let mut o = Vec::with_capacity(b.len()); let mut i = 0;
    while i < b.len() {
        match b[i] {
            b'+' => { o.push(b' '); i += 1; }
            b'%' if i + 2 < b.len() => {
                match std::str::from_utf8(&b[i + 1..i + 3]).ok().and_then(|h| u8::from_str_radix(h, 16).ok()) { Some(v) => { o.push(v); i += 3; } None => { o.push(b'%'); i += 1; } } }
            c => { o.push(c); i += 1; }
        }
    }
    String::from_utf8_lossy(&o).to_string()
}

/// Citește o cerere. `max_body`: plafon pentru corp (altfel `Err("Cerere prea mare")`).
pub fn read_request(s: &mut TcpStream, max_body: usize) -> Result<Req, String> {
    let _ = s.set_read_timeout(Some(Duration::from_secs(30)));
    let mut buf: Vec<u8> = Vec::new(); let mut tmp = [0u8; 8192];
    let head_end = loop {
        if let Some(p) = buf.windows(4).position(|w| w == b"\r\n\r\n") { break p; }
        if buf.len() > 65536 { return Err("antete prea mari".into()); }
        let n = s.read(&mut tmp).map_err(|e| e.to_string())?; if n == 0 { return Err("conexiune închisă".into()); }
        buf.extend_from_slice(&tmp[..n]);
    };
    let head = String::from_utf8_lossy(&buf[..head_end]).to_string();
    let mut lines = head.split("\r\n"); let first = lines.next().unwrap_or("");
    let mut it = first.split(' '); let (method, target) = (it.next().unwrap_or("").to_string(), it.next().unwrap_or("/").to_string());
    let mut headers = HashMap::new();
    for l in lines { if let Some((k, v)) = l.split_once(':') { headers.insert(k.trim().to_lowercase(), v.trim().to_string()); } }
    let (path, qs) = match target.split_once('?') { Some((p, q)) => (p.to_string(), q.to_string()), None => (target.clone(), String::new()) };
    let mut query = HashMap::new();
    for kv in qs.split('&').filter(|x| !x.is_empty()) { let (k, v) = kv.split_once('=').unwrap_or((kv, "")); query.insert(pct_decode(k), pct_decode(v)); }
    let len: usize = headers.get("content-length").and_then(|v| v.parse().ok()).unwrap_or(0);
    if len > max_body { return Err("Cerere prea mare".into()); }
    let mut body = buf[head_end + 4..].to_vec();
    while body.len() < len { let n = s.read(&mut tmp).map_err(|e| e.to_string())?; if n == 0 { break; } body.extend_from_slice(&tmp[..n]); if body.len() > max_body { return Err("Cerere prea mare".into()); } }
    body.truncate(len);
    Ok(Req { method, path: pct_decode(&path), query, headers, body })
}

pub struct Out { s: TcpStream, pub started: bool }
impl Out {
    pub fn new(s: TcpStream) -> Out { Out { s, started: false } }
    fn status_text(c: u16) -> &'static str { match c { 200 => "OK", 302 => "Found", 400 => "Bad Request", 403 => "Forbidden", 404 => "Not Found", 405 => "Method Not Allowed", 429 => "Too Many Requests", 500 => "Internal Server Error", 501 => "Not Implemented", 502 => "Bad Gateway", _ => "OK" } }
    pub fn raw(&mut self, code: u16, headers: &[(&str, String)], body: &[u8]) {
        if self.started { return; } self.started = true;
        let mut h = format!("HTTP/1.1 {code} {}\r\nconnection: close\r\ncontent-length: {}\r\n", Self::status_text(code), body.len());
        for (k, v) in headers { h.push_str(&format!("{k}: {v}\r\n")); }
        h.push_str("\r\n"); let _ = self.s.write_all(h.as_bytes()); let _ = self.s.write_all(body); let _ = self.s.flush();
    }
    pub fn text(&mut self, code: u16, t: &str) { self.raw(code, &[("content-type", "text/plain; charset=utf-8".into())], t.as_bytes()); }
    pub fn json(&mut self, code: u16, v: &Value) {
        if self.started { // fluxul a început: nu mai putem schimba antetele; trimitem eroarea ca ultimă linie
            let e = v["error"].as_str().unwrap_or("eroare"); self.emit(&serde_json::json!({"error": e})); return; }
        self.raw(code, &[("content-type", "application/json".into())], v.to_string().as_bytes());
    }
    /// Începe un răspuns NDJSON în flux.
    pub fn stream(&mut self) {
        if self.started { return; } self.started = true;
        let _ = self.s.write_all(b"HTTP/1.1 200 OK\r\nconnection: close\r\ncontent-type: application/x-ndjson\r\ncache-control: no-store\r\n\r\n");
        let _ = self.s.flush();
    }
    pub fn emit(&mut self, v: &Value) { let _ = self.s.write_all(format!("{v}\n").as_bytes()); let _ = self.s.flush(); }
}
