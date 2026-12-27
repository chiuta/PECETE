// SPDX-License-Identifier: Apache-2.0
// Pornește serverul local real și verifică protecțiile de acces + rute principale.
use std::io::{BufRead, BufReader, Read, Write};
use std::net::TcpStream;
use std::process::{Child, Command, Stdio};

struct Srv {
    child: Child,
    port: u16,
    launch: String,
}
impl Drop for Srv {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

fn start(home: &std::path::Path) -> Srv {
    let mut child = Command::new(env!("CARGO_BIN_EXE_pecete"))
        .args(["gui", "--no-open", "--port", "0"])
        .env("PECETE_HOME", home)
        .env("PECETE_HEALTH_MS", "99999999")
        .stdout(Stdio::piped())
        .stderr(Stdio::null())
        .spawn()
        .unwrap();
    let mut line = String::new();
    BufReader::new(child.stdout.take().unwrap())
        .read_line(&mut line)
        .unwrap();
    let url = line
        .split_whitespace()
        .find(|w| w.starts_with("http://"))
        .unwrap()
        .to_string();
    let port: u16 = url
        .split(':')
        .nth(2)
        .unwrap()
        .split('/')
        .next()
        .unwrap()
        .parse()
        .unwrap();
    Srv {
        child,
        port,
        launch: url.split("k=").nth(1).unwrap().to_string(),
    }
}
fn req(
    s: &Srv,
    method: &str,
    path: &str,
    host: Option<&str>,
    extra: &[(&str, &str)],
    body: &str,
) -> (u16, String, String) {
    let mut t = TcpStream::connect(("127.0.0.1", s.port)).unwrap();
    let mut r = format!(
        "{method} {path} HTTP/1.1\r\nHost: {}\r\nConnection: close\r\ncontent-length: {}\r\ncontent-type: application/json\r\n",
        host.map(String::from)
            .unwrap_or(format!("127.0.0.1:{}", s.port)),
        body.len()
    );
    for (k, v) in extra {
        r += &format!("{k}: {v}\r\n");
    }
    r += "\r\n";
    r += body;
    t.write_all(r.as_bytes()).unwrap();
    let mut out = String::new();
    t.read_to_string(&mut out).unwrap();
    let (head, body) = out.split_once("\r\n\r\n").unwrap_or((&out, ""));
    (
        head.split_whitespace().nth(1).unwrap().parse().unwrap(),
        head.to_string(),
        body.to_string(),
    )
}

#[test]
fn acces_si_rute() {
    let home = std::env::temp_dir().join(format!("pecete-gui-test-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&home);
    let s = start(&home);
    assert_eq!(
        req(&s, "GET", "/", Some("evil.example"), &[], "").0,
        403,
        "Host străin"
    );
    assert_eq!(req(&s, "GET", "/", None, &[], "").0, 403, "fără cookie");
    assert_eq!(
        req(&s, "GET", "/?k=gresit", None, &[], "").0,
        403,
        "cheie greșită"
    );
    let (c, head, _) = req(&s, "GET", &format!("/?k={}", s.launch), None, &[], "");
    assert_eq!(c, 302);
    let cookie = head
        .lines()
        .find(|l| l.to_lowercase().starts_with("set-cookie"))
        .unwrap()
        .split(": ")
        .nth(1)
        .unwrap()
        .split(';')
        .next()
        .unwrap()
        .to_string();
    assert!(
        head.to_lowercase().contains("httponly") && head.to_lowercase().contains("samesite=strict")
    );
    assert_eq!(
        req(&s, "GET", &format!("/?k={}", s.launch), None, &[], "").0,
        403,
        "cheia de lansare e de unică folosință"
    );
    let (c, head, page) = req(&s, "GET", "/", None, &[("cookie", &cookie)], "");
    assert_eq!(c, 200);
    assert!(
        head.to_lowercase().contains("content-security-policy")
            && head.to_lowercase().contains("x-frame-options: deny")
    );
    assert!(!page.contains("__TOKEN__") && page.contains("<script nonce="));
    let tok: String = {
        let i = page
            .find(|ch: char| ch.is_ascii_hexdigit())
            .map(|_| ())
            .and(regex_find48(&page))
            .expect("jeton în pagină");
        i
    };
    let h = [("cookie", cookie.as_str()), ("x-pecete", tok.as_str())];
    assert_eq!(
        req(&s, "GET", "/api/stores", None, &[("cookie", &cookie)], "").0,
        403,
        "fără jeton"
    );
    assert_eq!(
        req(&s, "GET", "/api/stores", None, &[("x-pecete", &tok)], "").0,
        403,
        "fără cookie"
    );
    assert_eq!(req(&s, "GET", "/api/stores", None, &h, "").0, 200);
    assert_eq!(
        req(&s, "GET", "/api/inspect?repo=..%2Fx", None, &h, "").0,
        400,
        "nume de depozit invalid"
    );
    // rutele portate ulterior: validare + configurări locale (fără rețea)
    assert_eq!(
        req(&s, "POST", "/api/privacy", None, &h, r#"{"repo":"../x"}"#).0,
        400
    );
    assert_eq!(
        req(&s, "POST", "/api/submission", None, &h, r#"{"repo":"a/b"}"#).0,
        400,
        "fără audit"
    );
    assert_eq!(
        req(&s, "GET", "/api/assistant?repo=zz&store=play", None, &h, "").0,
        400
    );
    assert_eq!(
        req(
            &s,
            "POST",
            "/api/assistant",
            None,
            &h,
            r#"{"repo":"a/b","store":"play","step":"x1","done":true}"#
        )
        .0,
        200
    );
    let (c, _, b) = req(&s, "GET", "/api/shots/info", None, &h, "");
    assert_eq!(c, 200);
    assert!(b.contains("presets"));
    let (c, _, b) = req(&s, "GET", "/api/translate/config", None, &h, "");
    assert_eq!(c, 200);
    assert!(b.contains("langs"));
    assert_eq!(
        req(
            &s,
            "POST",
            "/api/translate/config",
            None,
            &h,
            r#"{"backend":"libretranslate","url":"http://exemplu.invalid:5000"}"#
        )
        .0,
        400,
        "gazdă non-locală fără acord"
    );
    assert_eq!(
        req(
            &s,
            "POST",
            "/api/status/ids",
            None,
            &h,
            r#"{"ids":{"a/b":{"play":"ro.exemplu.app"}}}"#
        )
        .0,
        200
    );
    let (_, _, b) = req(&s, "GET", "/api/status/ids", None, &h, "");
    assert!(b.contains("ro.exemplu.app"));
    let (c, _, b) = req(&s, "GET", "/api/channels/list", None, &h, "");
    assert_eq!(c, 200);
    assert!(b.contains("scoop"));
    assert_eq!(
        req(
            &s,
            "POST",
            "/api/incremental/mark",
            None,
            &h,
            r#"{"items":[{"repo":"a/b","sha":"0123456789012345678901234567890123456789"}]}"#
        )
        .0,
        200
    );
    // cheie + seif
    let (c, _, b) = req(&s, "POST", "/api/key", None, &h, "");
    assert_eq!(c, 200);
    assert!(b.contains("\"exists\":true"));
    assert_eq!(
        req(
            &s,
            "POST",
            "/api/vault/init",
            None,
            &h,
            r#"{"pass":"scurta"}"#
        )
        .0,
        400
    );
    assert_eq!(
        req(
            &s,
            "POST",
            "/api/vault/init",
            None,
            &h,
            r#"{"pass":"o parola suficient de lunga"}"#
        )
        .0,
        200
    );
    let (c, _, b) = req(
        &s,
        "POST",
        "/api/vault/put",
        None,
        &h,
        r#"{"entry":{"store":"play","username":"a@b.ro","password":"p1","totp":"JBSWY3DPEHPK3PXP"}}"#,
    );
    assert_eq!(c, 200, "{b}");
    let (_, _, l) = req(&s, "POST", "/api/vault/list", None, &h, "");
    assert!(l.contains("a@b.ro") && !l.contains("p1\""));
    // blocare după încercări greșite
    req(&s, "POST", "/api/vault/lock", None, &h, "");
    for _ in 0..5 {
        assert_eq!(
            req(
                &s,
                "POST",
                "/api/vault/unlock",
                None,
                &h,
                r#"{"pass":"gresita gresita"}"#
            )
            .0,
            400
        );
    }
    assert_eq!(
        req(
            &s,
            "POST",
            "/api/vault/unlock",
            None,
            &h,
            r#"{"pass":"o parola suficient de lunga"}"#
        )
        .0,
        429,
        "blocare după 5 greșeli"
    );
    // plan de lansare
    let plan = r#"{"apps":[{"repo":"u/a","kind":"rust"},{"repo":"u/b","kind":"android"}],"start":"2026-12-14","settings":{"tz":"UTC"}}"#;
    let (c, _, b) = req(&s, "POST", "/api/rollout/plan", None, &h, plan);
    assert_eq!(c, 200);
    assert!(b.contains("\"has\":true"));
    let (_, _, b) = req(
        &s,
        "POST",
        "/api/rollout/halt",
        None,
        &h,
        r#"{"on":true,"reason":"test"}"#,
    );
    assert!(b.contains("\"halted\":true"));
    let (_, _, b) = req(
        &s,
        "POST",
        "/api/rollout/tick",
        None,
        &h,
        r#"{"execute":true}"#,
    );
    assert!(
        b.contains("\"halted\":true"),
        "oprirea de urgență blochează lansarea"
    );
    let _ = std::fs::remove_dir_all(&home);
}

fn regex_find48(s: &str) -> Option<String> {
    let b = s.as_bytes();
    let mut i = 0;
    while i + 48 <= b.len() {
        if b[i..i + 48]
            .iter()
            .all(|c| c.is_ascii_hexdigit() && !c.is_ascii_uppercase())
            && (i + 48 == b.len() || !b[i + 48].is_ascii_hexdigit())
            && (i == 0 || !b[i - 1].is_ascii_hexdigit())
        {
            return Some(s[i..i + 48].to_string());
        }
        i += 1;
    }
    None
}

fn raw(s: &Srv, bytes: &[u8]) -> u16 {
    let mut t = TcpStream::connect(("127.0.0.1", s.port)).unwrap();
    let _ = t.write_all(bytes);
    let mut out = String::new();
    let _ = t.read_to_string(&mut out);
    out.split_whitespace()
        .nth(1)
        .and_then(|c| c.parse().ok())
        .unwrap_or(0)
}

#[test]
fn incadrare_http_stricta() {
    let home = std::env::temp_dir().join(format!("pecete-gui-frame-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&home);
    let s = start(&home);
    let h = format!("Host: 127.0.0.1:{}\r\n", s.port);
    assert_eq!(
        raw(
            &s,
            format!("POST /api/stores HTTP/1.1\r\n{h}Transfer-Encoding: chunked\r\n\r\n0\r\n\r\n")
                .as_bytes()
        ),
        400,
        "chunked"
    );
    assert_eq!(
        raw(
            &s,
            format!(
                "POST /api/stores HTTP/1.1\r\n{h}Content-Length: 1\r\nContent-Length: 1\r\n\r\nx"
            )
            .as_bytes()
        ),
        400,
        "CL dublat"
    );
    assert_eq!(
        raw(
            &s,
            format!("POST /api/stores HTTP/1.1\r\n{h}Content-Length: abc\r\n\r\n").as_bytes()
        ),
        400,
        "CL invalid"
    );
    assert_eq!(
        raw(&s, format!("GET / HTTP/2\r\n{h}\r\n").as_bytes()),
        400,
        "versiune"
    );
    assert_eq!(
        raw(
            &s,
            format!("GET / HTTP/1.1\r\n{h}Bad Name: x\r\n\r\n").as_bytes()
        ),
        400,
        "nume de antet cu spațiu"
    );
    assert_eq!(
        raw(
            &s,
            format!("DELETE /api/keys HTTP/1.1\r\n{h}\r\n").as_bytes()
        ),
        405,
        "metodă"
    );
    // corp mare, neautentificat: respins din antete, fără a-l citi
    assert_eq!(
        raw(
            &s,
            format!("POST /api/restore HTTP/1.1\r\n{h}Content-Length: 50000000\r\n\r\n").as_bytes()
        ),
        403,
        "fără jeton"
    );
    let big = format!("GET / HTTP/1.1\r\n{h}X: {}\r\n\r\n", "a".repeat(40000));
    assert_eq!(raw(&s, big.as_bytes()), 431, "antete prea mari");
    let many: String = (0..150).map(|i| format!("X{i}: 1\r\n")).collect();
    assert_eq!(
        raw(&s, format!("GET / HTTP/1.1\r\n{h}{many}\r\n").as_bytes()),
        431,
        "prea multe antete"
    );
    // serverul rămâne viu după toate acestea
    assert_eq!(
        raw(&s, format!("GET / HTTP/1.1\r\n{h}\r\n").as_bytes()),
        403
    );
}
