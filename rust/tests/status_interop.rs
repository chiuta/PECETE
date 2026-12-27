// SPDX-License-Identifier: Apache-2.0
// Rulează `check_all` din Rust și din Node împotriva aceluiași server fals și compară rezultatele;
// verifică și semnăturile JWT (ES256, RS256) cu cheile publice.
use pecete::status::*;
use serde_json::{Value, json};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::process::Command;
use std::sync::{Arc, Mutex};

type Seen = Arc<Mutex<Vec<(String, String, String)>>>; // metodă+cale, antet authorization, corp
fn handle(mut s: TcpStream, seen: Seen) {
    let mut rd = BufReader::new(s.try_clone().unwrap());
    let mut line = String::new();
    rd.read_line(&mut line).unwrap();
    let mut p = line.split_whitespace();
    let (m, path) = (
        p.next().unwrap_or("").to_string(),
        p.next().unwrap_or("").to_string(),
    );
    let (mut len, mut auth) = (0usize, String::new());
    loop {
        let mut h = String::new();
        rd.read_line(&mut h).unwrap();
        if h.trim().is_empty() {
            break;
        }
        let l = h.to_lowercase();
        if let Some(v) = l.strip_prefix("content-length:") {
            len = v.trim().parse().unwrap_or(0);
        }
        if l.starts_with("authorization:") {
            auth = h.splitn(2, ':').nth(1).unwrap().trim().to_string();
        }
    }
    let mut body = vec![0; len];
    rd.read_exact(&mut body).unwrap();
    let body = String::from_utf8_lossy(&body).to_string();
    seen.lock()
        .unwrap()
        .push((format!("{m} {path}"), auth, body));
    let (code, js): (u16, Value) = match (m.as_str(), path.split('?').next().unwrap()) {
        ("GET", "/lookup") => (
            200,
            json!({"resultCount": 1, "results": [{"version": "1.4"}]}),
        ),
        ("GET", "/store/apps/details") => {
            if path.contains("missing") {
                (404, json!({}))
            } else {
                (200, json!({}))
            }
        }
        ("GET", p) if p.starts_with("/api/v1/packages/") => (
            200,
            json!({"packageName": "x.y", "suggestedVersionCode": 42}),
        ),
        ("GET", p) if p.starts_with("/fdroid/api/v1/packages/") => (404, json!({})),
        ("GET", p) if p.starts_with("/v2/snaps/info/") => (
            200,
            json!({"snap": {"name": "s"}, "channel-map": [{"version": "3.1"}]}),
        ),
        ("GET", p) if p.starts_with("/api/v5/addons/addon/") => (
            200,
            json!({"slug": "ext", "current_version": {"version": "0.9"}}),
        ),
        ("GET", p) if p.starts_with("/detail/") => (302, json!({})),
        ("GET", "/v1/apps") => (200, json!({"data": [{"id": "A1"}]})),
        ("GET", p) if p.starts_with("/v1/apps/A1/appStoreVersions") => (
            200,
            json!({"data": [{"attributes": {"appVersionState": "IN_REVIEW", "versionString": "2.0"}}]}),
        ),
        ("POST", "/token") => (200, json!({"access_token": "TOK"})),
        ("POST", p) if p.ends_with("/edits") => (200, json!({"id": "E1"})),
        ("GET", p) if p.ends_with("/tracks/production") => {
            (200, json!({"releases": [{"status": "draft"}]}))
        }
        ("DELETE", _) => (200, json!({})),
        ("POST", p) if p.ends_with("/oauth2/token") => (200, json!({"access_token": "MS"})),
        ("GET", p) if p.starts_with("/v1.0/my/applications/") && p.ends_with("/status") => (
            200,
            json!({"status": "Certification", "statusDetails": {"errors": [{"details": "ceva"}]}}),
        ),
        ("GET", p) if p.starts_with("/v1.0/my/applications/") => {
            (200, json!({"pendingApplicationSubmission": {"id": "S1"}}))
        }
        ("POST", "/api/oauth2/v1/token") => (200, json!({"access_token": "HW"})),
        ("GET", "/api/publish/v2/app-info") => (200, json!({"appInfo": {"releaseState": 3}})),
        _ => (404, json!({})),
    };
    let b = js.to_string();
    let st = match code {
        302 => "302 Found",
        404 => "404 Not Found",
        _ => "200 OK",
    };
    let loc = if code == 302 { "Location: /x\r\n" } else { "" };
    let _ = write!(
        s,
        "HTTP/1.1 {st}\r\n{loc}content-type: application/json\r\ncontent-length: {}\r\nconnection: close\r\n\r\n{b}",
        b.len()
    );
}
#[test]
fn status_matches_node() {
    let dir = std::env::temp_dir().join(format!("pst-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap();
    std::fs::write(dir.join("k.mjs"), r#"import { generateKeyPairSync } from 'node:crypto';
const ec = generateKeyPairSync('ec', { namedCurve: 'prime256v1', privateKeyEncoding: { type: 'pkcs8', format: 'pem' }, publicKeyEncoding: { type: 'spki', format: 'pem' } });
const rsa = generateKeyPairSync('rsa', { modulusLength: 2048, privateKeyEncoding: { type: 'pkcs8', format: 'pem' }, publicKeyEncoding: { type: 'spki', format: 'pem' } });
console.log(JSON.stringify({ ec, rsa }));"#).unwrap();
    let k = match Command::new("node").arg(dir.join("k.mjs")).output() {
        Ok(o) if o.status.success() => serde_json::from_slice::<Value>(&o.stdout).unwrap(),
        _ => {
            eprintln!("node lipsește: test sărit");
            return;
        }
    };
    let listener = TcpListener::bind("127.0.0.1:0").unwrap();
    let port = listener.local_addr().unwrap().port();
    let seen: Seen = Arc::new(Mutex::new(vec![]));
    {
        let seen = seen.clone();
        std::thread::spawn(move || {
            for c in listener.incoming().flatten() {
                let s2 = seen.clone();
                std::thread::spawn(move || handle(c, s2));
            }
        });
    }
    let b = format!("http://127.0.0.1:{port}");
    let bases = json!({"apple": b, "play": b, "fdroid": b, "izzy": b, "snap": b, "amo": b, "msstore": b, "asc": b, "googleToken": format!("{b}/token"), "playApi": b, "msLogin": b, "msApi": b, "huawei": b});
    let sa =
        json!({"client_email": "svc@x.iam", "private_key": k["rsa"]["privateKey"]}).to_string();
    let env = json!({"ASC_KEY_ID": "KID", "ASC_ISSUER_ID": "ISS", "ASC_KEY": k["ec"]["privateKey"], "PLAY_SERVICE_ACCOUNT_JSON": sa, "MS_TENANT_ID": "T", "MS_CLIENT_ID": "C", "MS_CLIENT_SECRET": "S", "HUAWEI_CLIENT_ID": "H", "HUAWEI_CLIENT_SECRET": "HS"});
    let ids = json!({"appstore": "ro.x.app", "play": "ro.x.app", "fdroid": "ro.x.app", "izzy": "ro.x.app", "snap": "snapx", "extensions": "ext", "msstore": "9ABC", "huawei": "123", "galaxy": "q", "nimic": ""});
    for mode in ["public", "both"] {
        std::fs::write(
            dir.join("in.json"),
            json!({"ids": ids, "env": env, "bases": bases, "mode": mode}).to_string(),
        )
        .unwrap();
        std::fs::write(dir.join("n.mjs"), r#"import { readFileSync } from 'node:fs'; import { pathToFileURL } from 'node:url'; import { join } from 'node:path'; const S = await import(pathToFileURL(join(process.argv[2], 'status.mjs')).href); const i = JSON.parse(readFileSync(process.argv[3], 'utf8'));
console.log(JSON.stringify(await S.checkAll(i.ids, { mode: i.mode, env: i.env, bases: i.bases })));"#).unwrap();
        let o = Command::new("node")
            .arg(dir.join("n.mjs"))
            .arg(root)
            .arg(dir.join("in.json"))
            .output()
            .unwrap();
        assert!(o.status.success(), "{}", String::from_utf8_lossy(&o.stderr));
        let want: Value = serde_json::from_slice(&o.stdout).unwrap();
        seen.lock().unwrap().clear();
        let got = check_all(&ids, mode, &env, &bases);
        assert_eq!(got, want, "mod {mode}");
        if mode == "both" {
            // semnăturile JWT capturate de serverul fals
            let unb64url = |x: &str| -> Result<Vec<u8>, String> {
                use base64::Engine;
                base64::engine::general_purpose::URL_SAFE_NO_PAD
                    .decode(x)
                    .map_err(|e| e.to_string())
            };
            let log = seen.lock().unwrap().clone();
            let asc = log
                .iter()
                .find(|x| x.0.starts_with("GET /v1/apps?"))
                .unwrap()
                .1
                .trim_start_matches("Bearer ")
                .to_string();
            let g = log.iter().find(|x| x.0 == "POST /token").unwrap().2.clone();
            let assertion = g.split("assertion=").nth(1).unwrap().to_string();
            for (jwt, alg) in [(asc, "ES256"), (assertion, "RS256")] {
                let parts: Vec<&str> = jwt.split('.').collect();
                assert_eq!(parts.len(), 3, "{jwt}");
                let hdr: Value = serde_json::from_slice(&unb64url(parts[0]).unwrap()).unwrap();
                assert_eq!(hdr["alg"], alg);
                let sig = unb64url(parts[2]).unwrap();
                let data = format!("{}.{}", parts[0], parts[1]);
                let v = Command::new("node").arg("-e").arg(r#"const c=require('node:crypto');const [alg,pub,data,sig]=process.argv.slice(1);const s=Buffer.from(sig,'base64');
const ok=alg==='ES256'?c.verify('sha256',Buffer.from(data),{key:pub,dsaEncoding:'ieee-p1363'},s):c.verify('sha256',Buffer.from(data),pub,s);console.log(ok)"#)
                    .args([alg, k[if alg == "ES256" { "ec" } else { "rsa" }]["publicKey"].as_str().unwrap(), &data, &b64(&sig)]).output().unwrap();
                assert_eq!(
                    String::from_utf8_lossy(&v.stdout).trim(),
                    "true",
                    "semnătură {alg} invalidă"
                );
            }
        }
    }
}
fn b64(b: &[u8]) -> String {
    pecete::crypto::b64(b)
}
