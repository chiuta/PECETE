// SPDX-License-Identifier: Apache-2.0
// Teste de întărire: blocare fără ocolire paralelă, restaurare atomică, schimbare de parolă, antete API.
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
    port: u16,
    method: &str,
    path: &str,
    extra: &[(&str, &str)],
    body: &str,
) -> (u16, String, String) {
    let mut t = TcpStream::connect(("127.0.0.1", port)).unwrap();
    let mut r = format!(
        "{method} {path} HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nConnection: close\r\ncontent-length: {}\r\ncontent-type: application/json\r\n",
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
fn find48(s: &str) -> Option<String> {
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
fn login(s: &Srv) -> (String, String) {
    let (_, head, _) = req(s.port, "GET", &format!("/?k={}", s.launch), &[], "");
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
    let (_, _, page) = req(s.port, "GET", "/", &[("cookie", &cookie)], "");
    (cookie, find48(&page).expect("jeton"))
}

#[test]
fn blocarea_nu_se_ocoleste_in_paralel() {
    let home = std::env::temp_dir().join(format!("pecete-hard-lock-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&home);
    let s = start(&home);
    let (c, t) = login(&s);
    let h = [("cookie", c.as_str()), ("x-pecete", t.as_str())];
    assert_eq!(
        req(
            s.port,
            "POST",
            "/api/vault/init",
            &h,
            r#"{"pass":"o parola suficient de lunga"}"#
        )
        .0,
        200
    );
    req(s.port, "POST", "/api/vault/lock", &h, "");
    let port = s.port;
    let (c2, t2) = (c.clone(), t.clone());
    let hs: Vec<_> = (0..8)
        .map(|_| {
            let (c, t) = (c2.clone(), t2.clone());
            std::thread::spawn(move || {
                req(
                    port,
                    "POST",
                    "/api/vault/unlock",
                    &[("cookie", &c), ("x-pecete", &t)],
                    r#"{"pass":"gresita gresita"}"#,
                )
                .0
            })
        })
        .collect();
    let codes: Vec<u16> = hs.into_iter().map(|j| j.join().unwrap()).collect();
    assert!(
        codes.iter().filter(|&&c| c == 400).count() <= 5,
        "{codes:?}"
    );
    assert!(
        codes.iter().filter(|&&c| c == 429).count() >= 3,
        "{codes:?}"
    );
    assert_eq!(
        req(
            s.port,
            "POST",
            "/api/vault/unlock",
            &h,
            r#"{"pass":"o parola suficient de lunga"}"#
        )
        .0,
        429,
        "parola corectă tot blocată"
    );
    let _ = std::fs::remove_dir_all(&home);
}

#[test]
fn restaurare_atomica_si_antete() {
    let home = std::env::temp_dir().join(format!("pecete-hard-restore-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&home);
    let s = start(&home);
    let (c, t) = login(&s);
    let h = [("cookie", c.as_str()), ("x-pecete", t.as_str())];
    let (code, head, _) = req(s.port, "GET", "/api/stores", &h, "");
    assert_eq!(code, 200);
    let hl = head.to_lowercase();
    assert!(
        hl.contains("cache-control: no-store") && hl.contains("x-content-type-options: nosniff"),
        "{head}"
    );
    // copie cu un nume nepermis și unul valid cu conținut corupt: nu se scrie nimic
    let bad =
        r#"{"kind":"pecete-backup","v":1,"files":{"../evil":"aGk=","ok.txt":"!!nu-e-b64!!"}}"#;
    let (code, _, _) = req(
        s.port,
        "POST",
        "/api/restore",
        &h,
        &serde_json::json!({"data": bad, "pass": "x", "apply": true}).to_string(),
    );
    assert_eq!(code, 400);
    assert!(!home.join("ok.txt").exists() && !home.parent().unwrap().join("evil").exists());
    let _ = std::fs::remove_dir_all(&home);
}

#[test]
fn schimbare_parola_esuata_pastreaza_parola_veche() {
    let home = std::env::temp_dir().join(format!("pecete-hard-pw-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&home);
    let s = start(&home);
    let (c, t) = login(&s);
    let h = [("cookie", c.as_str()), ("x-pecete", t.as_str())];
    let old = "o parola suficient de lunga";
    assert_eq!(
        req(
            s.port,
            "POST",
            "/api/vault/init",
            &h,
            &format!(r#"{{"pass":"{old}"}}"#)
        )
        .0,
        200
    );
    assert_eq!(
        req(
            s.port,
            "POST",
            "/api/vault/passwd",
            &h,
            &format!(r#"{{"old":"gresita gresita","next":"alta parola suficient de lunga"}}"#)
        )
        .0,
        400,
        "parolă veche greșită"
    );
    assert_eq!(
        req(
            s.port,
            "POST",
            "/api/vault/passwd",
            &h,
            &format!(r#"{{"old":"{old}","next":"scurta"}}"#)
        )
        .0,
        400,
        "parolă nouă prea scurtă"
    );
    req(s.port, "POST", "/api/vault/lock", &h, "");
    assert_eq!(
        req(
            s.port,
            "POST",
            "/api/vault/unlock",
            &h,
            &format!(r#"{{"pass":"{old}"}}"#)
        )
        .0,
        200,
        "parola veche încă funcționează"
    );
    let _ = std::fs::remove_dir_all(&home);
}
