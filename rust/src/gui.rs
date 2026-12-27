// SPDX-License-Identifier: Apache-2.0
//! Interfața locală PECETE (varianta Rust). Ascultă doar pe 127.0.0.1, cere cheie de lansare unică, cookie de sesiune
//! și jeton pe API; folosește GitHub CLI (`gh`) deja autentificat: nicio parolă și niciun token nu trec prin interfață.
use crate::assets;
use crate::core::Registry;
use crate::crypto::*;
use crate::dash;
use crate::http::*;
use crate::ops::{self, Journal, Memento};
use crate::pins;
use crate::rollout::{self, Rollout};
use crate::score;
use crate::seal;
use crate::util::*;
use crate::vault::{self, Vault};
use fancy_regex::Regex;
use serde_json::{Map, Value, json};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::io::Read;
use std::path::PathBuf;
use std::process::{Command, Stdio};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

const ENV_NAME: &str = "pecete-signing";
const WORKFLOW_PATH: &str = ".github/workflows/pecete-sign.yml";

struct Mem {
    pem: Option<String>,
    android: Option<Value>,
    at: Instant,
}
pub struct App {
    pub home: PathBuf,
    token: String,
    launch: String,
    session: String,
    launch_used: Mutex<bool>,
    git_name: String,
    git_email: String,
    kit: PathBuf,
    fwd_host: Option<Regex>,
    vault: Mutex<Vault>,
    vault_guard: Mutex<(u32, i64)>,
    key_guard: Mutex<(u32, i64)>,
    ro: Mutex<Rollout>,
    reg: Mutex<Registry>,
    mem: Mutex<Mem>,
    journal: Journal,
    pin_cache: Mutex<HashMap<String, Option<String>>>,
    stores: Value,
    guides: Value,
}

fn rx(p: &str) -> Regex {
    Regex::new(p).unwrap()
}
fn is(re: &Regex, s: &str) -> bool {
    re.is_match(s).unwrap_or(false)
}

// ---------- procese externe ----------
pub struct Run {
    pub code: i32,
    pub out: String,
    pub err: String,
}
pub fn run(cmd: &str, args: &[String], input: Option<&str>, timeout_s: u64) -> Run {
    let mut c = Command::new(cmd);
    c.args(args)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped());
    let Ok(mut ch) = c.spawn() else {
        return Run {
            code: 127,
            out: String::new(),
            err: format!("{cmd}: nu pot porni"),
        };
    };
    if let Some(mut si) = ch.stdin.take() {
        let inp = input.unwrap_or("").to_string();
        std::thread::spawn(move || {
            use std::io::Write;
            let _ = si.write_all(inp.as_bytes());
        });
    }
    let (mut so, mut se) = (ch.stdout.take().unwrap(), ch.stderr.take().unwrap());
    let t1 = std::thread::spawn(move || {
        let mut s = String::new();
        let mut b = Vec::new();
        let _ = so.read_to_end(&mut b);
        s.push_str(&String::from_utf8_lossy(&b));
        s
    });
    let t2 = std::thread::spawn(move || {
        let mut b = Vec::new();
        let _ = se.read_to_end(&mut b);
        String::from_utf8_lossy(&b).to_string()
    });
    let start = Instant::now();
    let code = loop {
        match ch.try_wait() {
            Ok(Some(st)) => break st.code().unwrap_or(1),
            Ok(None) => {
                if start.elapsed() > Duration::from_secs(timeout_s) {
                    let _ = ch.kill();
                    let _ = ch.wait();
                    break -1;
                }
                std::thread::sleep(Duration::from_millis(15));
            }
            Err(_) => break 1,
        }
    };
    Run {
        code,
        out: t1.join().unwrap_or_default().trim().to_string(),
        err: t2.join().unwrap_or_default().trim().to_string(),
    }
}
fn sv(a: &[&str]) -> Vec<String> {
    a.iter().map(|s| s.to_string()).collect()
}
/// `gh` cu reîncercări: la limită de cereri așteaptă (2×, 4×, 8× pauza de bază) în loc să eșueze imediat.
pub fn gh(args: &[String], input: Option<&str>) -> Run {
    let base: u64 = std::env::var("PECETE_BACKOFF_MS")
        .ok()
        .and_then(|v| v.parse().ok())
        .unwrap_or(15000);
    let rate =
        rx(r"(?i)rate limit|secondary rate|abuse detection|HTTP 429|retry-after|try again later");
    let mut i = 0;
    loop {
        let r = run("gh", args, input, 60);
        if r.code != 0 && i < 3 && is(&rate, &format!("{} {}", r.err, r.out)) {
            std::thread::sleep(Duration::from_millis(base * (1 << i)));
            i += 1;
            continue;
        }
        return r;
    }
}
fn first_line(r: &Run) -> String {
    let t = if r.err.is_empty() { &r.out } else { &r.err };
    t.lines().next().unwrap_or("").to_string()
}
fn gh_json(args: &[String]) -> Result<Value, String> {
    let r = gh(args, None);
    if r.code != 0 {
        return Err(if !r.err.is_empty() {
            r.err
        } else if !r.out.is_empty() {
            r.out
        } else {
            "gh a eșuat".into()
        });
    }
    serde_json::from_str(&r.out).map_err(|_| "răspuns gh invalid".into())
}

fn repo_re() -> Regex {
    rx(r"^[A-Za-z0-9][A-Za-z0-9._-]{0,99}/[A-Za-z0-9._-]{1,100}$")
}
fn bad_repo(v: &Value) -> bool {
    match v.as_str() {
        Some(r) => !is(&repo_re(), r) || r.contains(".."),
        None => true,
    }
}
/// Respinge nume de depozit ostile oriunde apar în cerere.
fn check_body(o: &Value, depth: usize) -> bool {
    if depth > 6 {
        return true;
    }
    match o {
        Value::Object(m) => {
            for (k, v) in m {
                if k == "repo" && bad_repo(v) {
                    return false;
                }
                if k == "repos" {
                    if let Some(a) = v.as_array() {
                        for x in a {
                            let r = if x.is_string() { x } else { &x["repo"] };
                            if bad_repo(r) {
                                return false;
                            }
                        }
                    }
                }
                if (v.is_object() || v.is_array()) && !check_body(v, depth + 1) {
                    return false;
                }
            }
            true
        }
        Value::Array(a) => a
            .iter()
            .all(|x| !(x.is_object() || x.is_array()) || check_body(x, depth + 1)),
        _ => true,
    }
}

impl App {
    fn p(&self, f: &str) -> PathBuf {
        self.home.join(f)
    }
    fn rd(&self, f: &str, d: Value) -> Value {
        std::fs::read_to_string(self.p(f))
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or(d)
    }
    fn wr(&self, f: &str, v: &Value) {
        let _ = write_atomic(
            &self.p(f),
            serde_json::to_string_pretty(v).unwrap().as_bytes(),
            true,
        );
    }
    fn jr(&self, t: &str, d: Value) {
        self.journal.add(t, d);
    }
    fn stores_arr(&self) -> &Vec<Value> {
        self.stores.as_array().unwrap()
    }
    fn store(&self, id: &str) -> Option<&Value> {
        self.stores_arr().iter().find(|s| s["id"] == id)
    }
    fn auto_stores(&self) -> BTreeMap<String, Vec<String>> {
        self.stores_arr()
            .iter()
            .filter(|s| {
                s["templates"]
                    .as_array()
                    .map(|t| !t.is_empty())
                    .unwrap_or(false)
            })
            .map(|s| {
                (
                    s["id"].as_str().unwrap().to_string(),
                    s["templates"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .filter_map(|t| t.as_str().map(String::from))
                        .collect(),
                )
            })
            .collect()
    }
    fn settings(&self) -> Value {
        let mut s = json!({"perAppKeys": true, "pin": true, "environment": false, "prMode": false, "dependabot": true});
        if let Some(o) = self.rd("settings.json", json!({})).as_object() {
            for (k, v) in o {
                s[k] = v.clone();
            }
        }
        s
    }
    fn save_settings(&self, inp: &Value) -> Value {
        let mut n = self.settings();
        for k in ["perAppKeys", "pin", "environment", "prMode", "dependabot"] {
            if let Some(b) = inp[k].as_bool() {
                n[k] = json!(b);
            }
        }
        self.wr("settings.json", &n);
        n
    }
    fn tz(&self) -> String {
        self.settings()["tz"]
            .as_str()
            .map(String::from)
            .unwrap_or_else(default_tz)
    }
    fn notify_cfg(&self) -> Value {
        self.rd("notify.json", json!({}))
    }
    fn key_path(&self) -> PathBuf {
        self.p("pecete.key")
    }
    fn pub_path(&self) -> PathBuf {
        self.p("pecete.pub")
    }
    fn reap(&self) {
        {
            let mut v = self.vault.lock().unwrap_or_else(|e| e.into_inner());
            v.expire();
        }
        let mut m = self.mem.lock().unwrap_or_else(|e| e.into_inner());
        if (m.pem.is_some() || m.android.is_some()) && m.at.elapsed() > Duration::from_secs(600) {
            m.pem = None;
            m.android = None;
        }
    }
    fn lock_keys(&self) {
        let mut m = self.mem.lock().unwrap_or_else(|e| e.into_inner());
        m.pem = None;
        m.android = None;
    }
    fn mem_pem(&self) -> Option<String> {
        let mut m = self.mem.lock().unwrap_or_else(|e| e.into_inner());
        if m.pem.is_some() && m.at.elapsed() > Duration::from_secs(600) {
            m.pem = None;
            m.android = None;
        }
        if m.pem.is_some() {
            m.at = Instant::now();
        }
        m.pem.clone()
    }
    /// Cheia principală: din memorie (deblocată), din fișier (nesecurizat) sau eroare clară dacă e protejată.
    fn master_pem(&self) -> R<String> {
        if let Some(p) = self.mem_pem() {
            return Ok(p);
        }
        if self.key_path().exists() {
            return Ok(std::fs::read_to_string(self.key_path())?);
        }
        if self.p("pecete.key.enc").exists() {
            return err("Cheia este protejată cu parolă. Deblochează-o la pasul 10 (Siguranță).");
        }
        err("Generează mai întâi cheia.")
    }
    fn android_meta(&self) -> R<Value> {
        {
            let mut m = self.mem.lock().unwrap_or_else(|e| e.into_inner());
            if m.pem.is_some() {
                if let Some(a) = m.android.clone() {
                    m.at = Instant::now();
                    return Ok(a);
                }
            }
        }
        if self.p("android.json").exists() {
            return Ok(serde_json::from_str(&std::fs::read_to_string(
                self.p("android.json"),
            )?)?);
        }
        if self.p("android.json.enc").exists() {
            return err(
                "Cheia Android este protejată cu parolă. Deblochează-o la pasul 10 (Siguranță).",
            );
        }
        err("Nu există cheie Android.")
    }
    fn key_state(&self) -> Value {
        if !self.pub_path().exists() {
            return json!({"exists": false, "home": self.home.to_string_lossy()});
        }
        let pubp = std::fs::read_to_string(self.pub_path()).unwrap_or_default();
        let prot = self.p("pecete.key.enc").exists();
        json!({"exists": true, "id": key_id_of_pub_pem(&pubp).unwrap_or_default(), "pub": pubp, "home": self.home.to_string_lossy(), "protected": prot, "unlocked": !prot || self.mem_pem().is_some()})
    }
    fn android_state(&self) -> Value {
        json!({"exists": self.p("android-release.jks").exists() && (self.p("android.json").exists() || self.p("android.json.enc").exists())})
    }
}

// ---------- operații cu GitHub ----------
fn detect_kind(names: &[String]) -> &'static str {
    let has = |n: &str| names.iter().any(|x| x == n);
    if has("Cargo.toml") {
        "rust"
    } else if names
        .iter()
        .any(|n| n.ends_with(".xcodeproj") || n.ends_with(".xcworkspace"))
    {
        "ios"
    } else if has("manifest.json") {
        "extension"
    } else if names
        .iter()
        .any(|n| is(&rx(r"^(build|settings)\.gradle(\.kts)?$"), n))
    {
        "android"
    } else if has("package.json") {
        "node"
    } else if names.iter().any(|n| n.to_lowercase().ends_with(".html")) {
        "html"
    } else {
        "other"
    }
}
fn inspect(repo: &str) -> Value {
    let mut out =
        json!({"repo": repo, "kind": "other", "workflow": false, "secrets": [], "release": null});
    match gh_json(&sv(&["api", &format!("repos/{repo}/contents")])) {
        Ok(Value::Array(a)) => {
            let names: Vec<String> = a
                .iter()
                .filter_map(|x| x["name"].as_str().map(String::from))
                .collect();
            out["kind"] = json!(detect_kind(&names));
        }
        Err(e) => {
            out["error"] = json!(e.lines().next().unwrap_or(""));
        }
        _ => {}
    }
    if let Ok(Value::Array(a)) = gh_json(&sv(&[
        "api",
        &format!("repos/{repo}/contents/.github/workflows"),
    ])) {
        out["workflow"] = json!(a.iter().any(|x| x["name"] == "pecete-sign.yml"));
    }
    if let Ok(Value::Array(a)) = gh_json(&sv(&["secret", "list", "-R", repo, "--json", "name"])) {
        out["secrets"] = json!(a.iter().map(|s| s["name"].clone()).collect::<Vec<_>>());
    }
    if let Ok(v) = gh_json(&sv(&["release", "view", "-R", repo, "--json", "tagName"])) {
        out["release"] = v["tagName"].clone();
    }
    out
}

impl App {
    fn put_file(
        &self,
        repo: &str,
        path: &str,
        content: &[u8],
        add_msg: &str,
        upd_msg: &str,
        branch: Option<&str>,
    ) -> R<()> {
        let q = branch
            .map(|b| format!("?ref={}", b.replace('/', "%2F")))
            .unwrap_or_default();
        let ex = gh(
            &sv(&[
                "api",
                &format!("repos/{repo}/contents/{path}{q}"),
                "-q",
                ".sha",
            ]),
            None,
        );
        let person = json!({"name": self.git_name, "email": self.git_email});
        let has = ex.code == 0 && !ex.out.is_empty();
        let mut body = json!({"message": if has { upd_msg } else { add_msg }, "content": b64(content), "committer": person, "author": person});
        if has {
            body["sha"] = json!(ex.out);
        }
        if let Some(b) = branch {
            body["branch"] = json!(b);
        }
        let r = gh(
            &sv(&[
                "api",
                "-X",
                "PUT",
                &format!("repos/{repo}/contents/{path}"),
                "--input",
                "-",
            ]),
            Some(&body.to_string()),
        );
        if r.code != 0 {
            let hint = if is(&rx(r"(?i)workflow"), &r.err) {
                " Rulează: gh auth refresh -s workflow"
            } else {
                ""
            };
            return err(format!("{}{hint}", first_line(&r)));
        }
        Ok(())
    }
    fn workflow_content(&self, tpl: &str, s: &Value, notes: &mut Vec<String>) -> String {
        let mut c = tpl.to_string();
        if s["pin"] == true {
            let mut cache = self.pin_cache.lock().unwrap_or_else(|e| e.into_inner());
            let (nc, pinned, failed) = pins::pin_workflow(
                &c,
                &mut |a| {
                    let r = gh(a, None);
                    (r.code, r.out)
                },
                &mut cache,
            );
            c = nc;
            if !failed.is_empty() {
                notes.push(format!(
                    "Nu am putut fixa pe SHA: {} (rămân pe etichetă)",
                    failed.join(", ")
                ));
            } else if !pinned.is_empty() {
                notes.push(format!("{} acțiuni fixate pe SHA", pinned.len()));
            }
        }
        c
    }
    fn put_workflow(
        &self,
        repo: &str,
        s: &Value,
        notes: &mut Vec<String>,
        branch: Option<&str>,
    ) -> R<()> {
        let mut c = self.workflow_content(assets::SIGN_YML, s, notes);
        if s["environment"] == true {
            // adaugă mediul cu aprobare manuală după „runs-on” din jobul „sign”
            let marker = "\n  sign:\n    runs-on: ";
            if let Some(i) = c.find(marker) {
                let from = i + marker.len();
                if let Some(j) = c[from..].find('\n') {
                    c.insert_str(from + j + 1, &format!("    environment: {ENV_NAME}\n"));
                }
            }
        }
        self.put_file(
            repo,
            WORKFLOW_PATH,
            c.as_bytes(),
            "Adaugă semnarea automată PECETE",
            "Actualizează semnarea PECETE",
            branch,
        )?;
        if s["dependabot"] == true {
            let q = branch
                .map(|b| format!("?ref={}", b.replace('/', "%2F")))
                .unwrap_or_default();
            let has = gh(
                &sv(&[
                    "api",
                    &format!("repos/{repo}/contents/.github/dependabot.yml{q}"),
                    "-q",
                    ".sha",
                ]),
                None,
            );
            if has.code != 0 || has.out.is_empty() {
                self.put_file(
                    repo,
                    ".github/dependabot.yml",
                    pins::DEPENDABOT.as_bytes(),
                    "Adaugă Dependabot pentru acțiunile GitHub",
                    "Actualizează Dependabot",
                    branch,
                )?;
            } else {
                notes.push("dependabot.yml există deja: l-am lăsat neschimbat".into());
            }
        }
        Ok(())
    }
    fn render_installer(&self, kind: &str, repo: &str, pub_pem: Option<&str>) -> String {
        let tpl = if kind == "sh" {
            assets::INSTALL_SH
        } else {
            assets::INSTALL_PS1
        };
        let pubp = pub_pem
            .map(String::from)
            .unwrap_or_else(|| std::fs::read_to_string(self.pub_path()).unwrap_or_default());
        tpl.replace("__REPO__", repo)
            .replace(
                "__APP__",
                &repo.split('/').nth(1).unwrap_or("").to_lowercase(),
            )
            .replace("__PUBKEY__", pubp.trim())
    }
    fn set_secret(&self, repo: &str, name: &str, value: &str, env: Option<&str>) -> R<()> {
        let mut a = sv(&["secret", "set", name, "-R", repo]);
        if let Some(e) = env {
            a.push("--env".into());
            a.push(e.into());
        }
        let r = gh(&a, Some(value));
        if r.code != 0 {
            return err(format!("{name}: {}", first_line(&r)));
        }
        Ok(())
    }
    fn ensure_environment(&self, repo: &str) -> bool {
        let me = gh(&sv(&["api", "user", "-q", ".id"]), None);
        let body = if me.out.chars().all(|c| c.is_ascii_digit()) && !me.out.is_empty() {
            json!({"reviewers": [{"type": "User", "id": me.out.parse::<u64>().unwrap_or(0)}]})
        } else {
            json!({})
        };
        gh(
            &sv(&[
                "api",
                "-X",
                "PUT",
                &format!("repos/{repo}/environments/{ENV_NAME}"),
                "--input",
                "-",
            ]),
            Some(&body.to_string()),
        )
        .code
            == 0
    }
    fn open_pr(&self, repo: &str, branch: &str, base: &str) -> R<String> {
        let body = json!({"title": "Adaugă semnarea și publicarea PECETE", "head": branch, "base": base, "body": "Modificări generate de PECETE (workflow-uri, instalatoare, Dependabot). Citește diferențele și îmbină-le când ești mulțumit."});
        let r = gh(
            &sv(&[
                "api",
                "-X",
                "POST",
                &format!("repos/{repo}/pulls"),
                "--input",
                "-",
            ]),
            Some(&body.to_string()),
        );
        if r.code == 0 {
            return Ok(serde_json::from_str::<Value>(&r.out)
                .ok()
                .and_then(|v| v["html_url"].as_str().map(String::from))
                .unwrap_or_default());
        }
        if is(&rx(r"(?i)already exists"), &format!("{}{}", r.err, r.out)) {
            return Ok("(cerere de îmbinare existentă)".into());
        }
        err(first_line(&r))
    }
    /// Instalează semnarea într-un depozit. Returnează true dacă a reușit.
    fn install(
        &self,
        repo: &str,
        android: bool,
        run_now: bool,
        installers: bool,
        emit: &mut dyn FnMut(Value),
    ) -> bool {
        let mut step = |s: &str, ok: bool, msg: String| {
            emit(json!({"repo": repo, "step": s, "ok": ok, "msg": msg}))
        };
        let mut st = self.settings();
        let mut notes: Vec<String> = vec![];
        let (mut branch, mut base): (Option<String>, String) = (None, String::new());
        let master = match self.master_pem() {
            Ok(m) => m,
            Err(e) => {
                step("cheie", false, e.0);
                return false;
            }
        };
        if st["prMode"] == true {
            let d = gh(
                &sv(&["api", &format!("repos/{repo}"), "-q", ".default_branch"]),
                None,
            );
            if d.code != 0 || d.out.is_empty() {
                let m = first_line(&d);
                step(
                    "ramură",
                    false,
                    if m.is_empty() {
                        "Nu găsesc ramura implicită".into()
                    } else {
                        m
                    },
                );
                return false;
            }
            base = d.out.clone();
            let b = "pecete/setup".to_string();
            let sha = gh(
                &sv(&[
                    "api",
                    &format!("repos/{repo}/git/ref/heads/{}", d.out),
                    "-q",
                    ".object.sha",
                ]),
                None,
            );
            if sha.code != 0 {
                step("ramură", false, first_line(&sha));
                return false;
            }
            let mk = gh(
                &sv(&[
                    "api",
                    "-X",
                    "POST",
                    &format!("repos/{repo}/git/refs"),
                    "-f",
                    &format!("ref=refs/heads/{b}"),
                    "-f",
                    &format!("sha={}", sha.out),
                ]),
                None,
            );
            if mk.code != 0 && !is(&rx(r"(?i)already exists"), &format!("{}{}", mk.err, mk.out)) {
                step("ramură", false, first_line(&mk));
                return false;
            }
            branch = Some(b);
        }
        let mut env: Option<&str> = None;
        if st["environment"] == true {
            if self.ensure_environment(repo) {
                env = Some(ENV_NAME);
            } else {
                notes.push("Aprobarea manuală nu este disponibilă pe planul acestui depozit; secretele rămân la nivel de depozit".into());
            }
        }
        if env.is_none() {
            st["environment"] = json!(false);
        }
        let mut dk: Option<(String, String, String, u64)> = None; // (priv, pub, keyId, epoch)
        let mut pub_for_installer: Option<String> = None;
        let res = (|| -> R<()> {
            if st["perAppKeys"] == true {
                let m = load_priv(&master)?;
                let mut reg = self.reg.lock().unwrap_or_else(|e| e.into_inner());
                let (k, pubp) = reg.ensure(&m, repo)?;
                let epoch = reg.get(repo).and_then(|e| e["epoch"].as_u64()).unwrap_or(1);
                dk = Some((
                    priv_pem(&k)?,
                    pubp.clone(),
                    key_id(&k.verifying_key())?,
                    epoch,
                ));
                pub_for_installer = Some(pubp);
            }
            self.put_workflow(repo, &st, &mut notes, branch.as_deref())
        })();
        if let Err(e) = res {
            step("workflow", false, e.0);
            return false;
        }
        step(
            "workflow",
            true,
            format!(
                "Workflow scris{}{}",
                branch
                    .as_ref()
                    .map(|b| format!(" pe ramura {b}"))
                    .unwrap_or_default(),
                if notes.is_empty() {
                    String::new()
                } else {
                    format!(" · {}", notes.join(" · "))
                }
            ),
        );
        let secret_val = dk.as_ref().map(|d| d.0.clone()).unwrap_or(master.clone());
        if let Err(e) = self.set_secret(repo, "PECETE_KEY", &secret_val, env) {
            step("cheie", false, e.0);
            return false;
        }
        step(
            "cheie",
            true,
            match &dk {
                Some(d) => format!(
                    "Cheie proprie aplicației (amprentă {}, epoca {}) trimisă ca secret{}",
                    d.2,
                    d.3,
                    if env.is_some() {
                        " în mediul cu aprobare"
                    } else {
                        ""
                    }
                ),
                None => {
                    "Cheia principală trimisă ca secret (o scurgere ar afecta toate aplicațiile)"
                        .into()
                }
            },
        );
        if android && self.android_state()["exists"] == true {
            let r = (|| -> R<()> {
                let meta = self.android_meta()?;
                let jks = std::fs::read(self.p("android-release.jks"))?;
                self.set_secret(repo, "ANDROID_KEYSTORE_B64", &b64(&jks), env)?;
                self.set_secret(
                    repo,
                    "ANDROID_KEYSTORE_PASSWORD",
                    meta["password"].as_str().unwrap_or(""),
                    env,
                )?;
                self.set_secret(
                    repo,
                    "ANDROID_KEY_ALIAS",
                    meta["alias"].as_str().unwrap_or(""),
                    env,
                )
            })();
            match r {
                Ok(_) => step("android", true, "Cheia Android trimisă ca secret".into()),
                Err(e) => {
                    step("android", false, e.0);
                    return false;
                }
            }
        }
        if installers {
            let r = (|| -> R<()> {
                let b = branch.as_deref();
                self.put_file(
                    repo,
                    ".pecete/install.sh",
                    self.render_installer("sh", repo, pub_for_installer.as_deref())
                        .as_bytes(),
                    "Adaugă instalator PECETE (Linux/macOS)",
                    "Actualizează instalatorul PECETE (Linux/macOS)",
                    b,
                )?;
                self.put_file(
                    repo,
                    ".pecete/install.ps1",
                    self.render_installer("ps1", repo, pub_for_installer.as_deref())
                        .as_bytes(),
                    "Adaugă instalator PECETE (Windows)",
                    "Actualizează instalatorul PECETE (Windows)",
                    b,
                )
            })();
            let kid = dk
                .as_ref()
                .map(|d| d.2.clone())
                .unwrap_or_else(|| self.key_state()["id"].as_str().unwrap_or("").to_string());
            match r {
                Ok(_) => step(
                    "instalatoare",
                    true,
                    format!(
                        "Instalare verificată cu amprenta fixată: curl -fsSL https://raw.githubusercontent.com/{repo}/HEAD/.pecete/install.sh | PECETE_KEYID={kid} sh   ·   $env:PECETE_KEYID='{kid}'; irm https://raw.githubusercontent.com/{repo}/HEAD/.pecete/install.ps1 | iex"
                    ),
                ),
                Err(e) => step("instalatoare", false, e.0),
            }
        }
        if let Some(b) = &branch {
            match self.open_pr(repo, b, &base) {
                Ok(url) => step(
                    "cerere de îmbinare",
                    true,
                    format!("Deschisă: {url}. Semnarea pornește după ce o îmbini."),
                ),
                Err(e) => {
                    step("cerere de îmbinare", false, e.0);
                    return false;
                }
            }
        } else if run_now {
            std::thread::sleep(Duration::from_millis(2500));
            let r = gh(
                &sv(&["workflow", "run", "pecete-sign.yml", "-R", repo]),
                None,
            );
            step(
                "rulare",
                r.code == 0,
                if r.code == 0 {
                    "Semnarea ultimei versiuni a pornit".into()
                } else {
                    first_line(&r)
                },
            );
        }
        self.jr("install", json!({"repo": repo, "keyId": dk.as_ref().map(|d| d.2.clone()), "pr": branch.is_some(), "env": env.is_some()}));
        true
    }
    fn publish(&self, body: &Value, emit: &mut dyn FnMut(Value)) {
        let secrets_in = body["secrets"].as_object().cloned().unwrap_or_default();
        let repos: Vec<Value> = body["repos"]
            .as_array()
            .cloned()
            .unwrap_or_default()
            .into_iter()
            .take(300)
            .collect();
        let mut ok = 0;
        for item in &repos {
            let repo = item["repo"].as_str().unwrap_or("");
            let mut good = true;
            let chosen: Vec<&Value> = self
                .stores_arr()
                .iter()
                .filter(|s| {
                    item["stores"]
                        .as_array()
                        .map(|a| a.iter().any(|x| *x == s["id"]))
                        .unwrap_or(false)
                })
                .collect();
            let mut templates: Vec<String> = vec![];
            for s in &chosen {
                for t in s["templates"].as_array().unwrap() {
                    let t = t.as_str().unwrap().to_string();
                    if !templates.contains(&t) {
                        templates.push(t);
                    }
                }
            }
            let names = |k: &str| -> HashSet<String> {
                chosen
                    .iter()
                    .flat_map(|s| {
                        s[k].as_array()
                            .unwrap()
                            .iter()
                            .filter_map(|x| x["name"].as_str().map(String::from))
                    })
                    .collect()
            };
            let (allowed_s, allowed_v) = (names("secrets"), names("vars"));
            let mut step = |st: &str, o: bool, msg: String, good: &mut bool| {
                if !o {
                    *good = false;
                }
                emit(json!({"repo": repo, "step": st, "ok": o, "msg": msg}));
            };
            for t in &templates {
                let r = (|| -> R<()> {
                    let tpl = assets::publish_template(t)
                        .ok_or_else(|| Eroare(format!("șablon necunoscut: {t}")))?;
                    let mut pn = vec![];
                    let c = self.workflow_content(tpl, &self.settings(), &mut pn);
                    self.put_file(
                        repo,
                        &format!(".github/workflows/pecete-publish-{t}"),
                        c.as_bytes(),
                        &format!("Adaugă publicarea PECETE ({t})"),
                        &format!("Actualizează publicarea PECETE ({t})"),
                        None,
                    )
                })();
                match r {
                    Ok(_) => step(
                        "workflow",
                        true,
                        format!("Workflow pecete-publish-{t}"),
                        &mut good,
                    ),
                    Err(e) => step("workflow", false, format!("{t}: {}", e.0), &mut good),
                }
            }
            for (k, v) in &secrets_in {
                let v = v.as_str().unwrap_or("");
                if !allowed_s.contains(k) || v.trim().is_empty() {
                    continue;
                }
                match self.set_secret(repo, k, v, None) {
                    Ok(_) => step("secret", true, format!("Secret {k}"), &mut good),
                    Err(e) => step("secret", false, format!("{k}: {}", e.0), &mut good),
                }
            }
            for (k, v) in item["vars"].as_object().cloned().unwrap_or_default() {
                let v = v.as_str().unwrap_or("").trim().to_string();
                if !allowed_v.contains(&k) || v.is_empty() {
                    continue;
                }
                let r = gh(
                    &sv(&["variable", "set", &k, "-R", repo, "--body", &v]),
                    None,
                );
                step(
                    "variabilă",
                    r.code == 0,
                    if r.code == 0 {
                        format!("Variabila {k}")
                    } else {
                        format!("{k}: {}", first_line(&r))
                    },
                    &mut good,
                );
            }
            if templates.is_empty() {
                step(
                    "info",
                    true,
                    "Fără workflow de instalat pentru magazinele alese (doar pași manuali)".into(),
                    &mut good,
                );
            }
            if good {
                ok += 1;
            }
            emit(json!({"repo": repo, "step": "gata", "ok": good}));
        }
        emit(json!({"step": "final", "ok": ok == repos.len(), "done": ok, "total": repos.len()}));
    }
    fn audit_repos(&self, repos: &[Value], emit: &mut dyn FnMut(Value)) {
        let out = self.p("audits");
        let _ = std::fs::create_dir_all(&out);
        for item in repos.iter().take(300) {
            let repo = item["repo"].as_str().unwrap_or("");
            let name = repo.split('/').nth(1).unwrap_or("");
            let tmp = std::env::temp_dir().join(format!("pecete-audit-{}", rand_hex::<6>()));
            let _ = std::fs::create_dir_all(&tmp);
            let dir = tmp.join(name);
            let c = gh(
                &sv(&[
                    "repo",
                    "clone",
                    repo,
                    &dir.to_string_lossy(),
                    "--",
                    "--depth",
                    "1",
                    "-q",
                ]),
                None,
            );
            if c.code != 0 {
                emit(
                    json!({"repo": repo, "step": "audit", "ok": false, "msg": format!("Clonare eșuată: {}", first_line(&c))}),
                );
                let _ = std::fs::remove_dir_all(&tmp);
                continue;
            }
            let res = crate::audit::audit(&dir);
            let fp = crate::similarity::fingerprint(&dir, res.facts["readme"].as_str());
            let _ = std::fs::create_dir_all(self.p("fp"));
            let _ = std::fs::write(self.p(&format!("fp/{name}.json")), fp.to_string());
            secure(&self.p(&format!("fp/{name}.json")));
            let _ = std::fs::write(
                out.join(format!("{name}.md")),
                crate::audit::report(name, &res),
            );
            let _ = std::fs::write(
                out.join(format!("{name}.prompt.md")),
                crate::audit::repair_prompt(name, &res),
            );
            let n = |s: &str| res.findings.iter().filter(|f| f.sev == s).count();
            let rec = json!({"at": iso_ms(now_ms()), "blocante": n("blocant"), "avertismente": n("avertisment"), "sugestii": n("sugestie"), "kind": res.kind,
                "findings": res.findings.iter().map(|f| json!({"sev": f.sev, "msg": f.msg, "stores": f.stores})).collect::<Vec<_>>(), "facts": res.facts, "native": fp["native"].as_array().map(|a| a.len()).unwrap_or(0)});
            let _ = std::fs::write(out.join(format!("{name}.json")), rec.to_string());
            emit(
                json!({"repo": repo, "step": "audit", "ok": n("blocant") == 0, "msg": format!("{} blocante, {} avertismente, {} sugestii", n("blocant"), n("avertisment"), n("sugestie")),
                "findings": res.findings.iter().map(|f| json!({"sev": f.sev, "msg": f.msg, "stores": f.stores, "fix": f.fix.is_some()})).collect::<Vec<_>>()}),
            );
            let _ = std::fs::remove_dir_all(&tmp);
        }
        emit(json!({"step": "final", "ok": true, "dir": out.to_string_lossy()}));
    }
}

// ---------- ghid pas-cu-pas ----------
fn tpl_file(t: &str) -> String {
    format!("pecete-publish-{t}")
}
fn tpl_name(t: &str) -> Option<String> {
    let body = assets::publish_template(t)?;
    rx(r"(?m)^name:\s*(.+)$")
        .captures(body)
        .ok()
        .flatten()
        .map(|c| c[1].trim().to_string())
}
impl App {
    fn build_guide(&self, id: &str) -> Option<Value> {
        let st = self.store(id)?;
        let mut steps: Vec<Value> = vec![
            json!({"id": "audit", "title": "Auditul aplicației fără probleme blocante", "text": "Rulează auditul de la pasul 5 și repară ce e marcat „blocant”. Raportul și promptul de reparații sunt în ~/.pecete/audits.", "auto": "audit"}),
            json!({"id": "release", "title": "Există un release GitHub cu fișierele aplicației", "text": "Publică un release cu fișierele pentru fiecare platformă. PECETE le semnează automat, iar magazinele le iau de acolo.", "auto": "release"}),
            json!({"id": "account", "title": format!("Cont creat pe {}", st["name"].as_str().unwrap_or("")), "text": st["account"].as_str().unwrap_or(""), "link": st["signup"], "linkLabel": "Deschide pagina de înscriere", "auto": "account"}),
        ];
        let mut pre: Vec<Value> = match self.guides[id]["pre"].as_array() { Some(a) => a.clone(), None => st["manual"].as_array().cloned().unwrap_or_default().iter().enumerate().map(|(i, m)| {
            let m = m.as_str().unwrap_or(""); let long = m.chars().count() > 90;
            json!({"id": format!("n{i}"), "title": if long { format!("{}…", m.chars().take(87).collect::<String>()) } else { m.to_string() }, "text": if long { m } else { "" }}) }).collect() };
        let acct: HashSet<&str> = [
            "center", "console", "enroll", "dev", "seller", "account", "gitlab", "direct",
        ]
        .into_iter()
        .collect();
        let merged: Vec<Value> = pre
            .iter()
            .filter(|p| acct.contains(p["id"].as_str().unwrap_or("")))
            .cloned()
            .collect();
        pre.retain(|p| !acct.contains(p["id"].as_str().unwrap_or("")));
        if !merged.is_empty() {
            let parts: Vec<String> =
                std::iter::once(steps[2]["text"].as_str().unwrap_or("").to_string())
                    .chain(
                        merged
                            .iter()
                            .map(|m| m["text"].as_str().unwrap_or("").to_string()),
                    )
                    .filter(|t| !t.is_empty())
                    .collect();
            steps[2]["text"] = json!(parts.join(" "));
        }
        for mut p in pre {
            p["manual"] = json!(true);
            steps.push(p);
        }
        if !st["templates"].as_array().unwrap().is_empty() {
            steps.push(json!({"id": "config", "title": "Instalează workflow-ul și datele de acces", "text": "Completează câmpurile de mai jos. Secretele ajung criptate în GitHub, iar workflow-ul se adaugă în depozit.", "auto": "config", "form": true}));
            steps.push(json!({"id": "run", "title": "Pornește o publicare de probă", "text": "Rulează workflow-ul o dată. Pașii care lipsesc din configurare sunt sărit și afișați ca notă în jurnalul rulării.", "auto": "ran", "action": "run"}));
            steps.push(json!({"id": "ok", "title": "Ultima rulare s-a încheiat cu succes", "text": "Dacă a eșuat, deschide jurnalul rulării în GitHub Actions; cele mai frecvente cauze sunt un secret lipsă sau prima versiune netrimisă manual.", "auto": "lastok"}));
        } else {
            steps.push(json!({"id": "done", "title": "Aplicația este publicată și verificată", "text": "Deschide pagina aplicației în magazin și verifică versiunea, descrierea și capturile de ecran.", "manual": true}));
        }
        Some(
            json!({"store": {"id": st["id"], "name": st["name"], "cost": st["cost"], "signup": st["signup"], "templates": st["templates"], "secrets": st["secrets"], "vars": st["vars"], "notes": if self.guides[id].is_object() { st["manual"].clone() } else { json!([]) }}, "steps": steps}),
        )
    }
    fn repo_facts(&self, repo: &str) -> Value {
        let names = |v: Result<Value, String>| -> Vec<String> {
            v.ok()
                .and_then(|x| {
                    x.as_array().map(|a| {
                        a.iter()
                            .filter_map(|y| y["name"].as_str().map(String::from))
                            .collect()
                    })
                })
                .unwrap_or_default()
        };
        let release = gh_json(&sv(&["release", "view", "-R", repo, "--json", "tagName"]))
            .ok()
            .and_then(|v| v["tagName"].as_str().map(String::from));
        let secrets = names(gh_json(&sv(&[
            "secret", "list", "-R", repo, "--json", "name",
        ])));
        let vars = names(gh_json(&sv(&[
            "variable", "list", "-R", repo, "--json", "name",
        ])));
        let wf = names(gh_json(&sv(&[
            "api",
            &format!("repos/{repo}/contents/.github/workflows"),
        ])));
        let runs = gh_json(&sv(&[
            "run",
            "list",
            "-R",
            repo,
            "-L",
            "60",
            "--json",
            "workflowName,conclusion,status,createdAt",
        ]))
        .ok()
        .filter(|v| v.is_array())
        .unwrap_or(json!([]));
        json!({"release": release, "secrets": secrets, "vars": vars, "workflows": wf, "runs": runs})
    }
    fn eval_guide(&self, repo: &str, id: &str, facts: &Value) -> Option<Value> {
        let g = self.build_guide(id)?;
        let acc = self.load_acc();
        let tick = &acc["guide"];
        let name = repo.split('/').nth(1).unwrap_or("");
        let audit = self.rd(&format!("audits/{name}.json"), Value::Null);
        let st = &g["store"];
        let has = |k: &str, n: &str| {
            facts[k]
                .as_array()
                .map(|a| a.iter().any(|x| x == n))
                .unwrap_or(false)
        };
        let tpls: Vec<String> = st["templates"]
            .as_array()
            .unwrap()
            .iter()
            .filter_map(|t| t.as_str().map(String::from))
            .collect();
        let missing = |k: &str, fk: &str| -> Vec<String> {
            st[k]
                .as_array()
                .unwrap()
                .iter()
                .filter(|x| x["optional"] != true)
                .filter_map(|x| x["name"].as_str().map(String::from))
                .filter(|n| !has(fk, n))
                .collect()
        };
        let (ms, mv) = (missing("secrets", "secrets"), missing("vars", "vars"));
        let mw: Vec<String> = tpls
            .iter()
            .filter(|t| !has("workflows", &tpl_file(t)))
            .cloned()
            .collect();
        let runs_of = |t: &str| -> Vec<Value> {
            let n = tpl_name(t);
            facts["runs"]
                .as_array()
                .unwrap()
                .iter()
                .filter(|r| n.is_some() && r["workflowName"].as_str().map(String::from) == n)
                .cloned()
                .collect()
        };
        let out: Vec<Value> = g["steps"]
            .as_array()
            .unwrap()
            .iter()
            .map(|s| {
                let (mut state, mut detail) = ("todo", String::new());
                match s["auto"].as_str() {
                    Some("audit") => {
                        if audit.is_null() {
                            detail = "Auditul nu a rulat încă.".into();
                        } else if audit["blocante"].as_i64().unwrap_or(0) > 0 {
                            detail = format!("{} probleme blocante.", audit["blocante"]);
                        } else {
                            state = "done";
                        }
                    }
                    Some("release") => {
                        if let Some(r) = facts["release"].as_str() {
                            state = "done";
                            detail = r.into();
                        } else {
                            detail = "Nu există niciun release.".into();
                        }
                    }
                    Some("account") => {
                        if acc["done"][id] == true {
                            state = "done";
                        }
                    }
                    Some("config") => {
                        let m: Vec<String> = mw
                            .iter()
                            .map(|w| tpl_file(w))
                            .chain(ms.clone())
                            .chain(mv.clone())
                            .collect();
                        if m.is_empty() {
                            state = "done";
                        } else {
                            detail = format!("Lipsesc: {}", m.join(", "));
                        }
                    }
                    Some("ran") => {
                        if tpls.iter().all(|t| !runs_of(t).is_empty()) {
                            state = "done";
                        } else {
                            detail = "Nicio rulare încă.".into();
                        }
                    }
                    Some("lastok") => {
                        let last: Vec<Option<Value>> =
                            tpls.iter().map(|t| runs_of(t).first().cloned()).collect();
                        if !last.is_empty()
                            && last.iter().all(|r| {
                                r.as_ref()
                                    .map(|r| r["conclusion"] == "success")
                                    .unwrap_or(false)
                            })
                        {
                            state = "done";
                        } else {
                            let bad = last.iter().flatten().find(|r| {
                                r["status"] == "completed" && r["conclusion"] != "success"
                            });
                            detail = match bad {
                                Some(b) => format!(
                                    "Ultima rulare: {}",
                                    b["conclusion"].as_str().unwrap_or("null")
                                ),
                                None => "Încă nicio rulare reușită.".into(),
                            };
                        }
                    }
                    _ => {
                        if s["manual"] == true
                            && tick[format!("{repo}|{id}|{}", s["id"].as_str().unwrap_or(""))]
                                == true
                        {
                            state = "done";
                        }
                    }
                }
                json!({"id": s["id"], "state": state, "detail": detail})
            })
            .collect();
        let next = out
            .iter()
            .find(|x| x["state"] != "done")
            .map(|x| x["id"].clone())
            .unwrap_or(Value::Null);
        Some(
            json!({"steps": out, "done": out.iter().filter(|x| x["state"] == "done").count(), "total": out.len(), "next": next}),
        )
    }
    fn load_acc(&self) -> Value {
        self.rd("accounts.json", json!({"profile": {}, "done": {}}))
    }
    fn with_similarity(&self, apps: &mut [Value]) {
        let sim = self.rd("similarity.json", Value::Null);
        for a in apps.iter_mut() {
            let n = a["repo"]
                .as_str()
                .unwrap_or("")
                .split('/')
                .nth(1)
                .unwrap_or("")
                .to_string();
            let per = &sim["per"][&n];
            if per.is_object() {
                a["sim"] = per["max"].clone();
                a["simWith"] = per["with"].clone();
                a["common"] = per["common"].clone();
            }
            if let Some(nat) = sim["native"][&n].as_i64() {
                if a["kind"] == "html" && nat >= 3 {
                    a["native"] = json!(true);
                }
            }
        }
    }
    fn rollout_state(&self, ro: &mut Rollout) -> Value {
        ro.reload();
        let mut items: Vec<Value> = ro.s["items"]
            .as_object()
            .unwrap()
            .values()
            .cloned()
            .collect();
        items.sort_by(|a, b| a["date"].as_str().cmp(&b["date"].as_str()));
        let mut st = json!({"has": !ro.s["plan"].is_null(), "halted": ro.kill_switch(), "haltReason": ro.s["haltReason"].as_str().unwrap_or(""), "progress": ro.progress(), "health": ro.health(now_ms()),
            "summary": if ro.s["plan"]["summary"].is_object() { ro.s["plan"]["summary"].clone() } else { json!({}) }, "endDay": ro.s["plan"]["endDay"], "settings": if ro.s["plan"]["settings"].is_object() { ro.s["plan"]["settings"].clone() } else { rollout::default_settings() },
            "items": items, "auto": self.stores_arr().iter().filter(|s| s["templates"].as_array().map(|t| !t.is_empty()).unwrap_or(false)).filter_map(|s| s["id"].as_str().map(String::from)).collect::<Vec<_>>()});
        if st["endDay"].is_null() {
            st.as_object_mut().unwrap().remove("endDay");
        }
        st
    }
    fn gen_key(&self) -> R<Value> {
        std::fs::create_dir_all(&self.home)?;
        if self.pub_path().exists() {
            return Ok(self.key_state());
        }
        // cheia privată există: refacem doar partea publică, nu o suprascriem
        if self.key_path().exists() {
            let old = crate::crypto::load_priv(&std::fs::read_to_string(self.key_path())?)?;
            std::fs::write(self.pub_path(), pub_pem(&old.verifying_key())?)?;
            return Ok(self.key_state());
        }
        if self.p("pecete.key.enc").exists() {
            return err(
                "Există deja o cheie protejată cu parolă (pecete.key.enc), dar lipsește pecete.pub. Restaurează pecete.pub din copie; nu generez alta peste ea.",
            );
        }
        let k = generate_key();
        write_atomic(&self.key_path(), priv_pem(&k)?.as_bytes(), true)?;
        std::fs::write(self.pub_path(), pub_pem(&k.verifying_key())?)?;
        secure(&self.key_path());
        Ok(self.key_state())
    }
    fn gen_android(&self) -> R<Value> {
        if self.android_state()["exists"] == true {
            return Ok(self.android_state());
        }
        std::fs::create_dir_all(&self.home)?;
        let password = b64url(&rand_bytes::<18>());
        let alias = "pecete";
        let r = run(
            "keytool",
            &sv(&[
                "-genkeypair",
                "-keystore",
                &self.p("android-release.jks").to_string_lossy(),
                "-alias",
                alias,
                "-keyalg",
                "RSA",
                "-keysize",
                "4096",
                "-validity",
                "10000",
                "-storepass",
                &password,
                "-keypass",
                &password,
                "-dname",
                "CN=PECETE release",
            ]),
            None,
            120,
        );
        if r.code != 0 {
            return err(if r.code == 127 {
                "keytool lipsește: instalează un JDK (de ex. OpenJDK 21).".to_string()
            } else if !r.err.is_empty() {
                r.err
            } else {
                r.out
            });
        }
        write_atomic(
            &self.p("android.json"),
            json!({"alias": alias, "password": password})
                .to_string()
                .as_bytes(),
            true,
        )?;
        secure(&self.p("android-release.jks"));
        Ok(self.android_state())
    }
    fn state(&self) -> Value {
        let v = gh(&sv(&["--version"]), None);
        if v.code == 127 {
            return json!({"gh": {"installed": false}, "key": self.key_state(), "android": self.android_state()});
        }
        let u = gh(&sv(&["api", "user", "-q", ".login"]), None);
        json!({"gh": {"installed": true, "authed": u.code == 0 && !u.out.is_empty(), "user": if u.code == 0 { json!(u.out) } else { Value::Null }, "detail": if u.code == 0 { "".to_string() } else { u.err }},
            "key": self.key_state(), "android": self.android_state(), "git": {"name": self.git_name, "email": self.git_email}})
    }
}

// ---------- rutare ----------

fn read_json(req: &Req) -> Result<Value, String> {
    if req.body.is_empty() {
        return Ok(json!({}));
    }
    if req.body.len() > 1_000_000 && req.path != "/api/restore" {
        return Err("Cerere prea mare".into());
    }
    let v: Value =
        serde_json::from_slice(&req.body).map_err(|_| "Corp JSON invalid".to_string())?;
    if !check_body(&v, 0) {
        return Err("Nume de depozit invalid".into());
    }
    Ok(v)
}
/// Rezervă atomic o încercare (sub mutex) ÎNAINTE de scrypt: încercările paralele nu pot ocoli blocarea. Succesul o restituie (`guard_ok`).
fn throttle(g: &Mutex<(u32, i64)>) -> Option<String> {
    let mut l = g.lock().unwrap_or_else(|e| e.into_inner());
    if now_ms() < l.1 {
        return Some(format!(
            "Prea multe încercări. Așteaptă {} s.",
            (l.1 - now_ms() + 999) / 1000
        ));
    }
    l.0 += 1;
    if l.0 >= 5 {
        l.1 = now_ms() + (30i64 * (1i64 << (l.0 - 5).min(20))).min(3600) * 1000;
    }
    None
}
fn guard_ok(g: &Mutex<(u32, i64)>) {
    let mut l = g.lock().unwrap_or_else(|e| e.into_inner());
    *l = (0, 0);
}
fn guard_fail(_g: &Mutex<(u32, i64)>) {} // încercarea a fost deja numărată la rezervare

impl App {
    /// Verifică Host, cookie și jeton ÎNAINTE de a citi corpul; plafonul corpului: 1 MB (61 MB doar pentru restaurare, după autentificare).
    fn gate(&self, req: &Req) -> Result<usize, (u16, String)> {
        if req.method != "GET" && req.method != "POST" {
            return Err((405, "metodă nepermisă".into()));
        }
        let host = req.h("host");
        if !is(&rx(r"^(127\.0\.0\.1|localhost):\d+$"), host)
            && !self.fwd_host.as_ref().map(|r| is(r, host)).unwrap_or(false)
        {
            return Err((403, "host".into()));
        }
        if req.path.starts_with("/api/") {
            let cookie_ok = req
                .cookie("pecete")
                .map(|c| safe_eq(c.as_bytes(), self.session.as_bytes()))
                .unwrap_or(false);
            if !safe_eq(req.h("x-pecete").as_bytes(), self.token.as_bytes()) || !cookie_ok {
                return Err((403, "jeton invalid".into()));
            }
            return Ok(if req.path == "/api/restore" {
                61_000_000
            } else {
                1_000_000
            });
        }
        Ok(4096)
    }
}

fn handle(app: &Arc<App>, req: &Req, o: &mut Out) {
    let host = req.h("host");
    if !is(&rx(r"^(127\.0\.0\.1|localhost):\d+$"), host)
        && !app.fwd_host.as_ref().map(|r| is(r, host)).unwrap_or(false)
    {
        o.text(403, "host");
        return;
    }
    let cookie_ok = req
        .cookie("pecete")
        .map(|c| safe_eq(c.as_bytes(), app.session.as_bytes()))
        .unwrap_or(false);
    if req.method == "GET" && req.path == "/" {
        if let Some(k) = req.query.get("k").filter(|k| !k.is_empty()) {
            let mut used = app.launch_used.lock().unwrap_or_else(|e| e.into_inner());
            if !*used && safe_eq(k.as_bytes(), app.launch.as_bytes()) {
                *used = true;
                o.raw(
                    302,
                    &[
                        ("location", "/".into()),
                        (
                            "set-cookie",
                            format!("pecete={}; HttpOnly; SameSite=Strict; Path=/", app.session),
                        ),
                        ("cache-control", "no-store".into()),
                    ],
                    b"",
                );
                return;
            }
            o.text(
                403,
                "Cheia de lansare a fost deja folosită. Repornește PECETE pentru o sesiune nouă.",
            );
            return;
        }
        if !cookie_ok {
            o.text(403, "Deschide adresa afișată în terminal la pornirea PECETE (conține o cheie de lansare).");
            return;
        }
        let nonce = b64(&rand_bytes::<12>());
        let html = assets::INDEX_HTML
            .replacen("__TOKEN__", &app.token, 1)
            .replacen("<script>", &format!("<script nonce=\"{nonce}\">"), 1);
        o.raw(200, &[("content-type", "text/html; charset=utf-8".into()), ("cache-control", "no-store".into()), ("x-frame-options", "DENY".into()), ("x-content-type-options", "nosniff".into()), ("referrer-policy", "no-referrer".into()),
            ("content-security-policy", format!("default-src 'none'; script-src 'nonce-{nonce}'; style-src 'unsafe-inline'; img-src 'self' data:; connect-src 'self'; base-uri 'none'; form-action 'none'; frame-ancestors 'none'"))], html.as_bytes());
        return;
    }
    if !req.path.starts_with("/api/") {
        o.raw(404, &[], b"");
        return;
    }
    if !safe_eq(req.h("x-pecete").as_bytes(), app.token.as_bytes()) || !cookie_ok {
        o.json(403, &json!({"error": "jeton invalid"}));
        return;
    }
    let b = match read_json(req) {
        Ok(b) => b,
        Err(e) => {
            o.json(400, &json!({"error": e}));
            return;
        }
    };
    if let Err(e) = route(app, req, &b, o) {
        o.json(500, &json!({"error": e.0}));
    }
}

fn route(app: &Arc<App>, req: &Req, b: &Value, o: &mut Out) -> R<()> {
    let (p, post) = (req.path.as_str(), req.post());
    let h = &app.home;
    macro_rules! stream {
        ($body:expr) => {{
            o.stream();
            let mut emit = |v: Value| o.emit(&v);
            let f: &mut dyn FnMut(Value) = &mut emit;
            #[allow(clippy::redundant_closure_call)]
            ($body)(f);
            return Ok(());
        }};
    }
    match (p, post) {
        ("/api/state", _) => o.json(200, &app.state()),
        ("/api/repos", _) => {
            let mut owner = req.q("owner");
            if !owner.is_empty() && !is(&rx(r"^[A-Za-z0-9][A-Za-z0-9-]{0,38}$"), &owner) { o.json(400, &json!({"error": "Nume de proprietar invalid"})); return Ok(()); }
            if owner.is_empty() { owner = gh(&sv(&["api", "user", "-q", ".login"]), None).out; }
            match gh_json(&sv(&["repo", "list", &owner, "--limit", "300", "--json", "name,nameWithOwner,isPrivate,isArchived,isFork,pushedAt,description"])) { Ok(v) => o.json(200, &json!({"owner": owner, "repos": v})), Err(e) => o.json(502, &json!({"error": e})) }
        }
        ("/api/inspect", _) => { let r = req.q("repo"); if bad_repo(&json!(r)) { o.json(400, &json!({"error": "Nume de depozit invalid"})); } else { o.json(200, &inspect(&r)); } }
        ("/api/key", true) => o.json(200, &app.gen_key()?),
        ("/api/android", true) => match app.gen_android() { Ok(v) => o.json(200, &v), Err(e) => o.json(500, &json!({"error": e.0})) },
        ("/api/stores", _) => o.json(200, &app.stores),
        ("/api/accounts", false) => o.json(200, &app.load_acc()),
        ("/api/accounts", true) => {
            let cur = app.load_acc();
            let clean = |v: &Value| -> Value { Value::Object(v.as_object().cloned().unwrap_or_default().into_iter().take(60).map(|(k, v)| (k.chars().take(60).collect::<String>(), match v { Value::Bool(_) => v, o => json!(o.as_str().map(String::from).unwrap_or_else(|| o.to_string()).chars().take(300).collect::<String>()) })).collect()) };
            let next = json!({"profile": if b["profile"].is_object() && !b["profile"].is_null() { clean(&b["profile"]) } else { cur["profile"].clone() }, "done": if b["done"].is_object() { clean(&b["done"]) } else { cur["done"].clone() }, "guide": if cur["guide"].is_object() { cur["guide"].clone() } else { json!({}) }});
            app.wr("accounts.json", &next); o.json(200, &next);
        }
        (_, _) if p.starts_with("/api/vault/") => vault_route(app, req, b, o, &p["/api/vault/".len()..]),
        (_, true) if p.starts_with("/api/key/") => key_route(app, b, o, &p["/api/key/".len()..])?,
        ("/api/settings", false) => o.json(200, &json!({"settings": app.settings(), "notify": app.notify_cfg(), "key": app.key_state(), "tz": default_tz(), "node": format!("rust {}", env!("CARGO_PKG_VERSION"))})),
        ("/api/settings", true) => {
            let s = app.save_settings(&b["settings"]);
            if b["notify"].is_object() {
                let n = json!({"desktop": b["notify"]["desktop"] == true, "ntfyUrl": b["notify"]["ntfyUrl"].as_str().unwrap_or("").chars().take(200).collect::<String>(), "ntfyTopic": b["notify"]["ntfyTopic"].as_str().unwrap_or("").chars().take(100).collect::<String>()});
                if !n["ntfyUrl"].as_str().unwrap_or("").is_empty() && !n["ntfyUrl"].as_str().unwrap().starts_with("https://") { o.json(400, &json!({"error": "Adresa ntfy trebuie să înceapă cu https://"})); return Ok(()); }
                app.wr("notify.json", &n);
            }
            app.jr("setări", s.clone()); o.json(200, &json!({"settings": s, "notify": app.notify_cfg()}));
        }
        ("/api/notify/test", true) => o.json(200, &ops::notify_desktop(&app.notify_cfg(), "PECETE", "Notificare de probă: dacă o vezi, alertele funcționează.")),
        ("/api/keys", false) => { let mut reg = app.reg.lock().unwrap_or_else(|e| e.into_inner()); *reg = Registry::open(&h.join("registry.json"));
            let repos: Vec<Value> = reg.d["repos"].as_object().unwrap().iter().map(|(r, v)| json!({"repo": r, "keyId": v["keyId"], "epoch": v["epoch"], "createdAt": v["createdAt"], "revoked": v["revoked"].as_array().map(|a| a.len()).unwrap_or(0)})).collect();
            o.json(200, &json!({"repos": repos, "revoked": reg.revoked_list()})); }
        ("/api/keys/rotate", true) => {
            let repo = b["repo"].as_str().unwrap_or("").to_string(); let reason: String = b["reason"].as_str().unwrap_or("rotație").chars().take(120).collect();
            let master = load_priv(&app.master_pem()?)?;
            let kid = { let mut reg = app.reg.lock().unwrap_or_else(|e| e.into_inner()); *reg = Registry::open(&h.join("registry.json")); let (k, _) = reg.rotate(&master, &repo, &reason)?; key_id(&k.verifying_key())? };
            app.jr("rotație cheie", json!({"repo": repo, "keyId": kid}));
            stream!(|emit: &mut dyn FnMut(Value)| { let ok = app.install(&repo, false, false, true, emit); emit(json!({"step": "final", "ok": ok})); });
        }
        ("/api/similarity", false) => o.json(200, &app.rd("similarity.json", json!({"pairs": [], "per": {}, "count": 0}))),
        ("/api/similarity", true) => {
            let mut fps: BTreeMap<String, Value> = BTreeMap::new();
            if let Ok(rd) = std::fs::read_dir(h.join("fp")) { for e in rd.flatten() { let n = e.file_name().to_string_lossy().to_string(); if let Some(stem) = n.strip_suffix(".json") { if let Some(v) = std::fs::read_to_string(e.path()).ok().and_then(|s| serde_json::from_str::<Value>(&s).ok()) { fps.insert(stem.to_string(), v); } } } }
            let r = crate::similarity::compare(&fps);
            let pairs: Vec<Value> = r["pairs"].as_array().unwrap().iter().filter(|x| x["score"].as_f64().unwrap_or(0.0) >= 0.2).take(400).map(|x| { let mut x = x.clone(); x["risk"] = json!(crate::similarity::risk_level(x["score"].as_f64().unwrap_or(0.0))); x }).collect();
            let native: Map<String, Value> = fps.iter().map(|(k, v)| (k.clone(), json!(v["native"].as_array().map(|a| a.len()).unwrap_or(0)))).collect();
            let out = json!({"at": iso_ms(now_ms()), "count": fps.len(), "pairs": pairs, "per": r["per"], "native": native}); app.wr("similarity.json", &out); o.json(200, &out);
        }
        ("/api/journal", false) => { let n = req.q("n").parse::<usize>().unwrap_or(200).clamp(1, 1000); o.json(200, &json!({"entries": app.journal.tail(n)})); }
        ("/api/journal/verify", false) => o.json(200, &app.journal.verify()),
        ("/api/journal/export", false) => o.raw(200, &[("content-type", "text/plain; charset=utf-8".into()), ("content-disposition", "attachment; filename=\"pecete-jurnal.txt\"".into())], app.journal.raw().as_bytes()),
        ("/api/backup", true) => {
            let (text, n) = ops::make_backup(h, b["pass"].as_str().unwrap_or(""))?; ops::mark_backup(h, now_ms()); app.jr("copie de rezervă", json!({"fisiere": n}));
            o.raw(200, &[("content-type", "application/json".into()), ("content-disposition", format!("attachment; filename=\"pecete-rezerva-{}.json\"", iso_day(now_ms())))], text.as_bytes());
        }
        ("/api/restore", true) => {
            if let Some(m) = throttle(&app.key_guard) { o.json(429, &json!({"error": m})); return Ok(()); }
            let data = match &b["data"] { Value::String(s) => s.clone(), v => v.to_string() };
            match ops::restore_backup(h, &data, b["pass"].as_str().unwrap_or(""), b["apply"] == true, b["overwrite"] == true) {
                Ok(r) => { guard_ok(&app.key_guard); if b["apply"] == true { app.jr("restaurare", json!({"fisiere": r["plan"].as_array().map(|a| a.len()).unwrap_or(0)})); } o.json(200, &r); }
                Err(e) => { guard_fail(&app.key_guard); o.json(400, &json!({"error": if is(&rx(r"(?i)parol|autentific|decript"), &e.0) { "Parolă greșită sau fișier alterat.".to_string() } else { e.0 }})); } }
        }
        ("/api/state/files", false) => o.json(200, &json!({"home": h.to_string_lossy(), "files": ops::list_state(h)})),
        ("/api/selfcheck", false) => o.json(200, &ops::self_check(&app.kit, std::fs::read_to_string(h.join("pecete.pub")).ok().as_deref())),
        ("/api/recovery", false) => { let mut r: Value = serde_json::from_str(assets::RECOVERY)?; r["profile"] = app.load_acc()["profile"].clone(); if r["profile"].is_null() { r["profile"] = json!({}); } o.json(200, &r); }
        ("/api/health", false) => o.json(200, &ops::run_health(h, &app.kit, &app.tz(), now_ms(), 30)),
        ("/api/memento", false) => { let m = Memento::open(&h.join("memento.json")); let today = local_day(now_ms(), &app.tz()); o.json(200, &json!({"items": m.status(&today, 30), "suggested": ops::memento_suggested(), "today": today})); }
        ("/api/memento", true) => {
            let mut m = Memento::open(&h.join("memento.json")); let today = local_day(now_ms(), &app.tz());
            let r: R<()> = match b["op"].as_str() {
                Some("add") => m.add(b["title"].as_str().unwrap_or(""), b["due"].as_str().unwrap_or(""), b["repeatDays"].as_i64().or_else(|| b["repeatDays"].as_str().and_then(|s| s.parse().ok())).unwrap_or(0), b["note"].as_str().unwrap_or("")).map(|_| ()),
                Some("done") => m.done(b["id"].as_str().unwrap_or(""), &today).map(|_| ()), Some("remove") => m.remove(b["id"].as_str().unwrap_or("")), _ => err("Operație necunoscută") };
            match r { Ok(_) => o.json(200, &json!({"items": m.status(&today, 30)})), Err(e) => o.json(400, &json!({"error": e.0})) }
        }
        ("/api/dash", false) => {
            let mut ro = app.ro.lock().unwrap_or_else(|e| e.into_inner()); ro.reload(); let items = ro.s["items"].as_object().cloned().unwrap_or_default();
            let mut best: Vec<Value> = vec![];
            for i in items.values() { if let Some(sc) = i["score"].as_f64() { let repo = i["repo"].as_str().unwrap_or(""); match best.iter_mut().find(|x| x["repo"] == repo) { Some(x) => { if x["score"].as_f64().unwrap_or(-1.0) < sc { x["score"] = json!(sc); } } None => best.push(json!({"repo": repo, "score": sc})) } } }
            let apps: Vec<Value> = best.iter().map(|x| { let repo = x["repo"].as_str().unwrap_or(""); let q = app.rd(&format!("quality/{}.json", repo.split('/').nth(1).unwrap_or("")), Value::Null);
                let ready = q.is_null() || q["compliance"]["findings"].as_array().map(|a| a.iter().all(|f| f["sev"] != "blocant")).unwrap_or(true);
                json!({"repo": repo, "score": x["score"], "kind": ro.s["kinds"][repo].as_str().unwrap_or("html"), "ready": ready}) }).collect();
            o.json(200, &json!({"rejections": dash::rejections(&items), "calibration": dash::calibration(&items), "pilot": dash::pilot(&apps)}));
        }
        ("/api/guide", _) => match app.build_guide(&req.q("store")) { Some(g) => o.json(200, &g), None => o.json(404, &json!({"error": "Magazin necunoscut"})) },
        ("/api/guide/check", true) => { let repo = b["repo"].as_str().unwrap_or(""); let facts = app.repo_facts(repo); match app.eval_guide(repo, b["store"].as_str().unwrap_or(""), &facts) { Some(r) => o.json(200, &r), None => o.json(404, &json!({"error": "Magazin necunoscut"})) } }
        ("/api/guide/tick", true) => {
            let mut a = app.load_acc(); if !a["guide"].is_object() { a["guide"] = json!({}); }
            let k = format!("{}|{}|{}", b["repo"].as_str().unwrap_or(""), b["store"].as_str().unwrap_or(""), b["step"].as_str().unwrap_or(""));
            if b["value"].as_bool().unwrap_or(false) || b["value"].as_str().map(|s| !s.is_empty()).unwrap_or(false) { a["guide"][&k] = json!(true); } else { a["guide"].as_object_mut().unwrap().remove(&k); }
            app.wr("accounts.json", &a); o.json(200, &json!({"ok": true}));
        }
        ("/api/guide/run", true) => {
            let Some(st) = app.store(b["store"].as_str().unwrap_or("")).filter(|s| !s["templates"].as_array().unwrap().is_empty()) else { o.json(400, &json!({"error": "Magazinul nu are workflow"})); return Ok(()); };
            let res: Vec<Value> = st["templates"].as_array().unwrap().iter().map(|t| { let t = t.as_str().unwrap_or(""); let r = gh(&sv(&["workflow", "run", &tpl_file(t), "-R", b["repo"].as_str().unwrap_or("")]), None);
                json!({"workflow": tpl_file(t), "ok": r.code == 0, "msg": if r.code == 0 { "".to_string() } else { first_line(&r) }}) }).collect();
            o.json(200, &json!({"results": res}));
        }
        ("/api/guide/overview", true) => {
            o.stream();
            for item in b["repos"].as_array().cloned().unwrap_or_default().iter().take(100) {
                let repo = item["repo"].as_str().unwrap_or(""); let facts = app.repo_facts(repo);
                for st in app.stores_arr() { if st["signup"].as_str().unwrap_or("").is_empty() || !st["kinds"].as_array().map(|k| k.contains(&item["kind"])).unwrap_or(false) { continue; }
                    if let Some(r) = app.eval_guide(repo, st["id"].as_str().unwrap_or(""), &facts) { o.emit(&json!({"repo": repo, "store": st["id"], "name": st["name"], "done": r["done"], "total": r["total"], "next": r["next"]})); } }
            }
        }
        ("/api/rollout", false) => { let mut ro = app.ro.lock().unwrap_or_else(|e| e.into_inner()); o.json(200, &app.rollout_state(&mut ro)); }
        ("/api/rollout/plan", true) => {
            let mut apps: Vec<Value> = b["apps"].as_array().cloned().unwrap_or_default().into_iter().take(500).filter(|a| is(&rx(r"^[\w.-]+/[\w.-]+$"), a["repo"].as_str().unwrap_or(""))).collect();
            if apps.is_empty() { o.json(400, &json!({"error": "Alege aplicațiile la pasul 3."})); return Ok(()); }
            let start = b["start"].as_str().filter(|s| is(&rx(r"^\d{4}-\d\d-\d\d$"), s)).map(String::from).unwrap_or_else(|| iso_day(now_ms()));
            for a in apps.iter_mut() { let n = a["repo"].as_str().unwrap_or("").split('/').nth(1).unwrap_or("").to_string(); let au = app.rd(&format!("audits/{n}.json"), Value::Null); if !au.is_null() { a["audit"] = au; } }
            app.with_similarity(&mut apps);
            let plan = rollout::build_plan(&apps, &start, &b["settings"]);
            let mut ro = app.ro.lock().unwrap_or_else(|e| e.into_inner()); ro.reload();
            for (key, f) in [("kinds", false), ("groups", true)] { if !ro.s[key].is_object() { ro.s[key] = json!({}); } for a in &apps { let repo = a["repo"].as_str().unwrap_or("").to_string(); let v = if f { a["group"].as_str().filter(|g| !g.is_empty()).unwrap_or(a["kind"].as_str().unwrap_or("")).to_string() } else { a["kind"].as_str().unwrap_or("").to_string() }; ro.s[key][&repo] = json!(v); } }
            ro.set_plan(&plan)?; o.json(200, &app.rollout_state(&mut ro));
        }
        ("/api/rank", true) => {
            let mut apps: Vec<Value> = b["apps"].as_array().cloned().unwrap_or_default().into_iter().take(500).collect();
            for a in apps.iter_mut() { let n = a["repo"].as_str().unwrap_or("").split('/').nth(1).unwrap_or("").to_string(); let au = app.rd(&format!("audits/{n}.json"), Value::Null); if !au.is_null() { a["audit"] = au; } }
            app.with_similarity(&mut apps);
            let ids: Vec<String> = match b["store"].as_str().filter(|s| is(&rx(r"^[\w-]+$"), s)) { Some(s) => vec![s.to_string()], None => { let mut v: Vec<String> = vec![]; for a in &apps { for st in rollout::stores_for(a["kind"].as_str().unwrap_or("other"), a["native"] == true) { if !v.iter().any(|x| x == st) { v.push(st.to_string()); } } } v } };
            let out: Map<String, Value> = ids.iter().map(|id| (id.clone(), json!(score::rank(&apps, id).iter().map(|r| json!({"repo": r.repo, "score": r.score, "reasons": r.reasons.iter().take(4).collect::<Vec<_>>()})).collect::<Vec<_>>()))).collect();
            o.json(200, &Value::Object(out));
        }
        ("/api/rollout/tick", true) => {
            let mut ro = app.ro.lock().unwrap_or_else(|e| e.into_inner()); let auto = app.auto_stores(); let now = now_ms();
            if b["execute"] == true { let wf_of = |st: &str| -> Vec<String> { app.store(st).map(|s| s["templates"].as_array().unwrap().iter().filter_map(|t| t.as_str().map(tpl_file)).collect()).unwrap_or_default() };
                rollout::reconcile(&mut ro, &mut |repo, wf| gh_json(&sv(&["run", "list", "-R", repo, "--workflow", wf, "--limit", "5", "--json", "status,conclusion,createdAt"])).ok().and_then(|v| v.as_array().cloned()).unwrap_or_default(), &wf_of, now); }
            let r = rollout::execute_tick(&mut ro, &auto, &mut |repo, tpl| { let x = gh(&sv(&["workflow", "run", &tpl_file(tpl), "-R", repo]), None); (x.code == 0, first_line(&x)) }, b["execute"] == true, now);
            let mut s = app.rollout_state(&mut ro); s["tick"] = r; o.json(200, &s);
        }
        ("/api/rollout/mark", true) => {
            let mut ro = app.ro.lock().unwrap_or_else(|e| e.into_inner()); ro.reload(); let (repo, store) = (b["repo"].as_str().unwrap_or(""), b["store"].as_str().unwrap_or(""));
            let r = if b["outcome"] == "submitted" { ro.mark_submitted(repo, store, now_ms()) } else { ro.record(repo, store, b["outcome"].as_str().unwrap_or(""), b["note"].as_str().unwrap_or(""), now_ms()) };
            match r { Ok(_) => o.json(200, &app.rollout_state(&mut ro)), Err(e) => o.json(400, &json!({"error": e.0})) }
        }
        ("/api/rollout/ack", true) => { if !is(&rx(r"^[\w-]+$"), b["store"].as_str().unwrap_or("")) { o.json(400, &json!({"error": "Magazin invalid"})); return Ok(()); } let mut ro = app.ro.lock().unwrap_or_else(|e| e.into_inner()); ro.reload(); ro.ack(b["store"].as_str().unwrap_or(""))?; o.json(200, &app.rollout_state(&mut ro)); }
        ("/api/rollout/halt", true) => { let mut ro = app.ro.lock().unwrap_or_else(|e| e.into_inner()); ro.reload(); ro.halt(b["on"] == true, b["reason"].as_str().unwrap_or(""), now_ms())?; o.json(200, &app.rollout_state(&mut ro)); }
        ("/api/rollout/reconcile", true) => {
            let mut ro = app.ro.lock().unwrap_or_else(|e| e.into_inner());
            let wf_of = |st: &str| -> Vec<String> { app.store(st).map(|s| s["templates"].as_array().unwrap().iter().filter_map(|t| t.as_str().map(tpl_file)).collect()).unwrap_or_default() };
            let r = rollout::reconcile(&mut ro, &mut |repo, wf| gh_json(&sv(&["run", "list", "-R", repo, "--workflow", wf, "--limit", "5", "--json", "status,conclusion,createdAt"])).ok().and_then(|v| v.as_array().cloned()).unwrap_or_default(), &wf_of, now_ms());
            app.jr("verificare workflow-uri", r.clone()); let mut s = app.rollout_state(&mut ro); if let (Some(so), Some(ro_)) = (s.as_object_mut(), r.as_object()) { for (k, v) in ro_ { so.insert(k.clone(), v.clone()); } } o.json(200, &s);
        }
        ("/api/rollout/retry", true) => {
            let mut ro = app.ro.lock().unwrap_or_else(|e| e.into_inner()); ro.reload(); let mut tries = app.rd("retries.json", json!({})); let mut n = 0;
            let items: Vec<Value> = ro.s["items"].as_object().unwrap().values().filter(|i| i["status"] == "failed").cloned().collect();
            o.stream();
            for it in items {
                let (repo, store) = (it["repo"].as_str().unwrap_or(""), it["store"].as_str().unwrap_or("")); let key = format!("{repo}|{store}");
                if let Err(why) = ops::can_retry(&tries, &key, 2, now_ms(), 600_000) { o.emit(&json!({"repo": repo, "store": store, "step": "omis", "ok": false, "msg": why})); continue; }
                let wfs: Vec<String> = app.store(store).map(|s| s["templates"].as_array().unwrap().iter().filter_map(|t| t.as_str().map(tpl_file)).collect()).unwrap_or_default(); let mut done = false;
                for wf in wfs {
                    let run0 = gh_json(&sv(&["run", "list", "-R", repo, "--workflow", &wf, "--limit", "1", "--json", "databaseId,conclusion"])).ok().and_then(|v| v.as_array().and_then(|a| a.first().cloned()));
                    let Some(run0) = run0 else { continue }; if run0["conclusion"] == "success" { continue; }
                    let id = run0["databaseId"].to_string(); let lg = gh(&sv(&["run", "view", &id, "-R", repo, "--log-failed"]), None); let cls = ops::classify_failure(&lg.out);
                    if !cls.retryable { o.emit(&json!({"repo": repo, "store": store, "step": "omis", "ok": false, "msg": format!("Nu reîncerc ({}): {}", cls.kind, cls.reason)})); done = true; break; }
                    let rr = gh(&sv(&["run", "rerun", &id, "-R", repo, "--failed"]), None);
                    if rr.code == 0 { tries[&key] = json!({"n": tries[&key]["n"].as_u64().unwrap_or(0) + 1, "at": now_ms()}); n += 1; o.emit(&json!({"repo": repo, "store": store, "step": "repornit", "ok": true, "msg": cls.reason})); }
                    else { o.emit(&json!({"repo": repo, "store": store, "step": "repornit", "ok": false, "msg": first_line(&rr)})); }
                    done = true; break;
                }
                if !done { o.emit(&json!({"repo": repo, "store": store, "step": "omis", "ok": false, "msg": "Nu am găsit rularea eșuată."})); }
            }
            app.wr("retries.json", &tries); if n > 0 { app.jr("reîncercări automate", json!({"n": n})); } o.emit(&json!({"step": "final", "ok": true, "retried": n}));
        }
        ("/api/audit", true) => { let repos = b["repos"].as_array().cloned().unwrap_or_default(); stream!(|emit: &mut dyn FnMut(Value)| app.audit_repos(&repos, emit)); }
        ("/api/publish", true) => stream!(|emit: &mut dyn FnMut(Value)| app.publish(b, emit)),
        ("/api/install", true) => {
            if app.key_state()["exists"] != true { o.json(400, &json!({"error": "Generează mai întâi cheia."})); return Ok(()); }
            let repos: Vec<Value> = b["repos"].as_array().cloned().unwrap_or_default().into_iter().take(300).collect();
            stream!(|emit: &mut dyn FnMut(Value)| { let mut ok = 0; for item in &repos { let repo = item["repo"].as_str().unwrap_or("");
                let good = app.install(repo, item["android"] == true, b["runNow"] == true, b["installers"] == true, emit); emit(json!({"repo": repo, "step": "gata", "ok": good})); if good { ok += 1; } }
                emit(json!({"step": "final", "ok": ok == repos.len(), "done": ok, "total": repos.len()})); });
        }
        _ => { if !route_extra(app, req, b, o)? { o.json(404, &json!({"error": "necunoscut"})); } }
    }
    Ok(())
}

fn vault_route(app: &Arc<App>, req: &Req, b: &Value, o: &mut Out, op: &str) {
    let mut v = app.vault.lock().unwrap_or_else(|e| e.into_inner());
    if op == "status" {
        let (e, u) = (v.exists(), v.unlocked());
        o.json(200, &json!({"exists": e, "unlocked": u}));
        return;
    }
    if !req.post() {
        o.json(405, &json!({"error": "Metodă nepermisă"}));
        return;
    }
    let s = |k: &str| b[k].as_str().unwrap_or("").to_string();
    let r: R<Value> = (|| {
        Ok(match op {
            "init" => {
                v.init(&s("pass"))?;
                json!({"ok": true})
            }
            "unlock" => {
                if let Some(m) = throttle(&app.vault_guard) {
                    o.json(429, &json!({"error": m}));
                    return Err(Eroare("__sent".into()));
                }
                match v.unlock(&s("pass")) {
                    Ok(_) => {
                        guard_ok(&app.vault_guard);
                        json!({"ok": true})
                    }
                    Err(e) => {
                        guard_fail(&app.vault_guard);
                        return Err(e);
                    }
                }
            }
            "lock" => {
                v.lock();
                json!({"ok": true})
            }
            "list" => json!({"entries": v.list()?}),
            "secret" => json!({"value": v.get(&s("id"), &s("field"))?}),
            "code" => {
                let (c, rem) = v.code(&s("id"))?;
                json!({"code": c, "remaining": rem})
            }
            "put" => json!({"id": v.put(&b["entry"])?}),
            "delete" => {
                v.remove(&s("id"))?;
                json!({"ok": true})
            }
            "gen" => {
                json!({"value": vault::generate_password(b["len"].as_u64().unwrap_or(24).clamp(12, 64) as usize)})
            }
            "passwd" => {
                v.change_passphrase(&s("old"), &s("next"))?;
                json!({"ok": true})
            }
            _ => return err("Operație necunoscută"),
        })
    })();
    match r {
        Ok(x) => o.json(200, &x),
        Err(e) if e.0 == "__sent" => {}
        Err(e) => o.json(
            if e.0 == "Operație necunoscută" {
                404
            } else {
                400
            },
            &json!({"error": e.0}),
        ),
    }
}

fn key_route(app: &Arc<App>, b: &Value, o: &mut Out, op: &str) -> R<()> {
    let h = &app.home;
    let pass = b["pass"].as_str().unwrap_or("");
    let (enc_k, plain_k, enc_a, plain_a) = (
        h.join("pecete.key.enc"),
        h.join("pecete.key"),
        h.join("android.json.enc"),
        h.join("android.json"),
    );
    if op == "lock" {
        app.lock_keys();
        o.json(200, &app.key_state());
        return Ok(());
    }
    if op == "protect" {
        if !plain_k.exists() {
            o.json(400, &json!({"error": if enc_k.exists() { "Cheia este deja protejată." } else { "Nu există cheie." }}));
            return Ok(());
        }
        let pem = std::fs::read(&plain_k)?;
        let enc = seal::seal(&pem, pass)?;
        if seal::unseal(&enc, pass)? != pem {
            o.json(
                500,
                &json!({"error": "Verificarea criptării a eșuat; nu am șters nimic."}),
            );
            return Ok(());
        }
        write_atomic(&enc_k, enc.as_bytes(), true)?;
        if plain_a.exists() {
            let a = std::fs::read(&plain_a)?;
            let ea = seal::seal(&a, pass)?;
            if seal::unseal(&ea, pass)? != a {
                o.json(500, &json!({"error": "Verificare Android eșuată."}));
                return Ok(());
            }
            write_atomic(&enc_a, ea.as_bytes(), true)?;
            std::fs::remove_file(&plain_a)?;
        }
        std::fs::remove_file(&plain_k)?;
        app.lock_keys();
        app.jr("cheie protejată", json!({}));
        o.json(200, &app.key_state());
        return Ok(());
    }
    if let Some(m) = throttle(&app.key_guard) {
        o.json(429, &json!({"error": m}));
        return Ok(());
    }
    if op == "unlock" || op == "unprotect" {
        if !enc_k.exists() {
            o.json(400, &json!({"error": "Cheia nu este protejată."}));
            return Ok(());
        }
        let res = (|| -> R<(String, Option<Value>)> {
            let pem =
                String::from_utf8_lossy(&seal::unseal(&std::fs::read_to_string(&enc_k)?, pass)?)
                    .to_string();
            let android = if enc_a.exists() {
                Some(serde_json::from_slice::<Value>(&seal::unseal(
                    &std::fs::read_to_string(&enc_a)?,
                    pass,
                )?)?)
            } else {
                None
            };
            Ok((pem, android))
        })();
        let (pem, android) = match res {
            Ok(x) => {
                guard_ok(&app.key_guard);
                x
            }
            Err(_) => {
                guard_fail(&app.key_guard);
                o.json(400, &json!({"error": "Parolă greșită sau fișier alterat."}));
                return Ok(());
            }
        };
        if op == "unlock" {
            {
                let mut m = app.mem.lock().unwrap_or_else(|e| e.into_inner());
                m.pem = Some(pem);
                m.android = android;
                m.at = Instant::now();
            }
            app.jr("cheie deblocată", json!({}));
            o.json(200, &app.key_state());
            return Ok(());
        }
        write_atomic(&plain_k, pem.as_bytes(), true)?;
        if let Some(a) = android {
            write_atomic(&plain_a, a.to_string().as_bytes(), true)?;
            let _ = std::fs::remove_file(&enc_a);
        }
        std::fs::remove_file(&enc_k)?;
        app.lock_keys();
        app.jr("protecție scoasă", json!({}));
        o.json(200, &app.key_state());
        return Ok(());
    }
    o.json(404, &json!({"error": "Operație necunoscută"}));
    Ok(())
}

// ---------- pornire ----------
pub fn start(port: u16, open: bool) -> R<()> {
    let home = home();
    std::fs::create_dir_all(&home)?;
    let kit = std::env::var_os("PECETE_KIT")
        .map(PathBuf::from)
        .unwrap_or_else(|| std::env::current_dir().unwrap_or_else(|_| PathBuf::from(".")));
    let fwd = match (
        std::env::var("CODESPACE_NAME"),
        std::env::var("GITHUB_CODESPACES_PORT_FORWARDING_DOMAIN"),
    ) {
        (Ok(n), Ok(d))
            if is(&rx(r"^[a-z0-9-]+$"), &n.to_lowercase())
                && is(&rx(r"^[a-z0-9.-]+$"), &d.to_lowercase()) =>
        {
            Regex::new(&format!(
                r"(?i)^{}-\d+\.{}$",
                fancy_regex::escape(&n),
                fancy_regex::escape(&d)
            ))
            .ok()
        }
        _ => None,
    };
    let mut ro = Rollout::open(&home.join("rollout.json"), Some(&home.join("HALT")));
    {
        let (jp, hp) = (home.join("journal.log"), home.clone());
        ro.on_event = Some(Box::new(move |ev: &Value| {
            let j = Journal::new(jp.clone());
            j.add(&format!("rollout:{}", ev["type"].as_str().unwrap_or("")), json!({"repo": ev["repo"], "store": ev["store"], "outcome": ev["outcome"], "msg": if ev["msg"].is_null() { ev["reason"].clone() } else { ev["msg"].clone() }}));
            let t = ev["type"].as_str().unwrap_or("");
            let oc = ev["outcome"].as_str().unwrap_or("");
            if t == "halt"
                || t == "dispatch_failed"
                || (t == "record" && (oc == "rejected" || oc == "warning"))
            {
                let cfg: Value = std::fs::read_to_string(hp.join("notify.json"))
                    .ok()
                    .and_then(|s| serde_json::from_str(&s).ok())
                    .unwrap_or(json!({}));
                let (ti, me) = (
                    format!("PECETE: {}", if oc.is_empty() { t } else { oc }),
                    format!(
                        "{} {}",
                        ev["repo"].as_str().unwrap_or(""),
                        ev["msg"].as_str().or(ev["reason"].as_str()).unwrap_or("")
                    ),
                );
                std::thread::spawn(move || {
                    ops::notify_desktop(&cfg, &ti, me.trim());
                });
            }
        }));
    }
    let app = Arc::new(App {
        token: hex(&rand_bytes::<24>()),
        launch: hex(&rand_bytes::<16>()),
        session: hex(&rand_bytes::<24>()),
        launch_used: Mutex::new(false),
        git_name: std::env::var("PECETE_GIT_NAME").unwrap_or_else(|_| "Alexio".into()),
        git_email: std::env::var("PECETE_GIT_EMAIL").unwrap_or_else(|_| "alexio@trom.tf".into()),
        kit,
        fwd_host: fwd,
        vault: Mutex::new(Vault::new(home.join("vault.enc"))),
        vault_guard: Mutex::new((0, 0)),
        key_guard: Mutex::new((0, 0)),
        ro: Mutex::new(ro),
        reg: Mutex::new(Registry::open(&home.join("registry.json"))),
        mem: Mutex::new(Mem {
            pem: None,
            android: None,
            at: Instant::now(),
        }),
        journal: Journal::new(home.join("journal.log")),
        pin_cache: Mutex::new(HashMap::new()),
        stores: serde_json::from_str(assets::STORES)?,
        guides: serde_json::from_str(assets::GUIDES)?,
        home,
    });
    let listener = match std::net::TcpListener::bind(("127.0.0.1", port)) {
        Ok(l) => l,
        Err(_) if port != 0 => std::net::TcpListener::bind(("127.0.0.1", 0))?,
        Err(e) => return Err(e.into()),
    };
    let port = listener.local_addr()?.port();
    let addr = format!("http://127.0.0.1:{port}/?k={}", app.launch);
    println!("PECETE rulează la {addr}\nAdresa se poate folosi o singură dată. Oprește cu Ctrl+C.");
    if let (Some(_), Ok(n), Ok(d)) = (
        &app.fwd_host,
        std::env::var("CODESPACE_NAME"),
        std::env::var("GITHUB_CODESPACES_PORT_FORWARDING_DOMAIN"),
    ) {
        println!(
            "În Codespaces (de pe telefon sau tabletă), deschide în browser adresa de port redirecționat: https://{n}-{port}.{d}/ — cheia de lansare rămâne cea de mai sus, în parametrul k."
        );
    }
    if open {
        let (c, a): (&str, Vec<&str>) = if cfg!(target_os = "macos") {
            ("open", vec![&addr])
        } else if cfg!(windows) {
            ("cmd", vec!["/c", "start", "", &addr])
        } else {
            ("xdg-open", vec![&addr])
        };
        let _ = Command::new(c)
            .args(a)
            .stdin(Stdio::null())
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .spawn();
    }
    {
        // verificare periodică de sănătate; notifică doar când apare o problemă nouă
        let a = app.clone();
        let every: u64 = std::env::var("PECETE_HEALTH_MS")
            .ok()
            .and_then(|v| v.parse().ok())
            .unwrap_or(6 * 3600 * 1000);
        std::thread::spawn(move || {
            std::thread::sleep(Duration::from_secs(15));
            loop {
                let r = ops::run_health(&a.home, &a.kit, &a.tz(), now_ms(), 30);
                let mut sig: Vec<String> = r["problems"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .map(|p| {
                        format!(
                            "{}{}",
                            p["id"].as_str().unwrap_or(""),
                            p["sev"].as_str().unwrap_or("")
                        )
                    })
                    .collect();
                sig.sort();
                let sig = sig.join("|");
                let last = std::fs::read_to_string(a.p("health-last.txt")).unwrap_or_default();
                if !sig.is_empty() && sig != last {
                    let msg: Vec<String> = r["problems"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .take(3)
                        .map(|p| p["msg"].as_str().unwrap_or("").to_string())
                        .collect();
                    let (cfg, ti, me) = (
                        a.notify_cfg(),
                        format!(
                            "PECETE: {}",
                            if r["ok"] == true {
                                "avertismente"
                            } else {
                                "probleme grave"
                            }
                        ),
                        msg.join(" · "),
                    );
                    ops::notify_desktop(&cfg, &ti, &me);
                }
                let _ = std::fs::write(a.p("health-last.txt"), &sig);
                std::thread::sleep(Duration::from_millis(every));
            }
        });
    }
    {
        // paznic: golește din RAM seiful și cheile după inactivitate, fără să aștepte o cerere
        let a = app.clone();
        std::thread::spawn(move || {
            loop {
                std::thread::sleep(Duration::from_secs(5));
                a.reap();
            }
        });
    }
    let active = Arc::new(std::sync::atomic::AtomicUsize::new(0));
    for conn in listener.incoming() {
        let Ok(mut s) = conn else { continue };
        let a = app.clone();
        if active.load(std::sync::atomic::Ordering::SeqCst) >= 64 {
            let mut o = Out::new(s);
            o.text(503, "ocupat");
            continue;
        }
        active.fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        let act = active.clone();
        std::thread::spawn(move || {
            let cl = match s.try_clone() {
                Ok(c) => c,
                Err(_) => {
                    act.fetch_sub(1, std::sync::atomic::Ordering::SeqCst);
                    return;
                }
            };
            let gate = |r: &Req| a.gate(r);
            match read_request(&mut s, &gate) {
                Ok(req) => {
                    let mut out = Out::new(cl);
                    let r = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                        handle(&a, &req, &mut out)
                    }));
                    if r.is_err() {
                        out.json(500, &json!({"error": "eroare internă"}));
                    }
                }
                Err((c, m)) => {
                    let mut out = Out::new(cl);
                    if c == 403 {
                        out.text(403, &m);
                    } else {
                        out.json(c, &json!({"error": m}));
                    }
                }
            }
            act.fetch_sub(1, std::sync::atomic::Ordering::SeqCst);
        });
    }
    Ok(())
}

// ---------- funcții portate din modulele auxiliare (calitate, depunere, canale, traduceri, capturi, stare) ----------
use crate::{channels, collection, quality, shots, status, translate};

fn repos_of(b: &Value, key: &str, n: usize) -> Vec<String> {
    b[key]
        .as_array()
        .cloned()
        .unwrap_or_default()
        .iter()
        .filter(|r| !bad_repo(r))
        .filter_map(|r| r.as_str().map(String::from))
        .take(n)
        .collect()
}
fn mk_tmp(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!(
        "pecete-{tag}-{}-{}",
        std::process::id(),
        rand_hex::<4>()
    ));
    let _ = std::fs::create_dir_all(&d);
    d
}
fn clone_repo(repo: &str, dir: &std::path::Path) -> Result<(), String> {
    let r = gh(
        &sv(&[
            "repo",
            "clone",
            repo,
            &dir.to_string_lossy(),
            "--",
            "--depth",
            "1",
            "-q",
        ]),
        None,
    );
    if r.code != 0 {
        let l = first_line(&r);
        return Err(if l.is_empty() {
            "clonare eșuată".into()
        } else {
            l
        });
    }
    Ok(())
}
fn walk_html(d: &std::path::Path, depth: u32, out: &mut Vec<PathBuf>) {
    let Ok(rd) = std::fs::read_dir(d) else { return };
    let re = rx(r"(?i)\.html?$");
    let mut es: Vec<_> = rd.flatten().collect();
    es.sort_by_key(|e| e.file_name());
    for e in es {
        let n = e.file_name().to_string_lossy().to_string();
        if n.starts_with('.') || n == "node_modules" {
            continue;
        }
        let f = e.path();
        if e.file_type().map(|t| t.is_dir()).unwrap_or(false) {
            if depth < 2 {
                walk_html(&f, depth + 1, out);
            }
        } else if is(&re, &n)
            && out.len() < 12
            && std::fs::metadata(&f)
                .map(|m| m.len() < 3_000_000)
                .unwrap_or(false)
        {
            out.push(f);
        }
    }
}
fn list_images(d: &std::path::Path) -> Vec<PathBuf> {
    fn go(d: &std::path::Path, out: &mut Vec<PathBuf>) {
        let Ok(rd) = std::fs::read_dir(d) else { return };
        for e in rd.flatten() {
            let p = e.path();
            if e.file_type().map(|t| t.is_dir()).unwrap_or(false) {
                go(&p, out);
            } else if is(&rx(r"(?i)\.(png|jpe?g)$"), &p.to_string_lossy()) {
                out.push(p);
            }
        }
    }
    let mut v = vec![];
    if d.exists() {
        go(d, &mut v);
    }
    v.sort();
    v
}
fn main_html_of(d: &std::path::Path) -> Option<PathBuf> {
    let re = rx(r"(?i)\.html?$");
    let mut hs: Vec<String> = std::fs::read_dir(d)
        .ok()?
        .flatten()
        .map(|e| e.file_name().to_string_lossy().to_string())
        .filter(|n| is(&re, n))
        .collect();
    hs.sort();
    if hs.is_empty() {
        return None;
    }
    if hs.iter().any(|h| h == "index.html") {
        return Some(d.join("index.html"));
    }
    hs.sort_by_key(|h| {
        std::cmp::Reverse(std::fs::metadata(d.join(h)).map(|m| m.len()).unwrap_or(0))
    });
    Some(d.join(&hs[0]))
}
fn today() -> String {
    iso_day(now_ms())
}
const VAR_TO_STORE: [(&str, &str); 6] = [
    ("PLAY_PACKAGE_NAME", "play"),
    ("IOS_BUNDLE_ID", "appstore"),
    ("MSSTORE_PRODUCT_ID", "msstore"),
    ("FIREFOX_ADDON_ID", "extensions"),
    ("HUAWEI_APP_ID", "huawei"),
    ("SNAP_NAME", "snap"),
];

impl App {
    fn release_data(&self, repo: &str) -> Value {
        let r = gh(
            &sv(&[
                "release",
                "view",
                "-R",
                repo,
                "--json",
                "tagName,assets,publishedAt",
            ]),
            None,
        );
        let rel: Option<Value> = serde_json::from_str(&r.out).ok();
        let mut app = json!({"repo": repo, "tag": rel.as_ref().map(|x| x["tagName"].clone()).filter(|x| !x.is_null()).unwrap_or(json!("")), "date": rel.as_ref().map(|x| x["publishedAt"].as_str().unwrap_or("").chars().take(10).collect::<String>()).unwrap_or_default(),
            "assets": rel.as_ref().and_then(|x| x["assets"].as_array()).map(|a| a.iter().map(|x| json!({"name": x["name"], "url": x["url"], "size": x["size"]})).collect::<Vec<_>>()).unwrap_or_default(), "sums": {}});
        if let Some(rel) = &rel {
            let s = gh(
                &sv(&[
                    "release",
                    "download",
                    rel["tagName"].as_str().unwrap_or(""),
                    "-R",
                    repo,
                    "-p",
                    "SHA256SUMS",
                    "-O",
                    "-",
                ]),
                None,
            );
            if s.code == 0 {
                let re = rx(r"^([0-9a-f]{64})\s+\*?(.+)$");
                for l in s.out.lines() {
                    if let Ok(Some(c)) = re.captures(l.trim()) {
                        app["sums"][&c[2]] = json!(c[1].to_string());
                    }
                }
            }
        }
        let meta = gh(
            &sv(&[
                "repo",
                "view",
                repo,
                "--json",
                "description,licenseInfo,homepageUrl",
            ]),
            None,
        );
        if let Ok(j) = serde_json::from_str::<Value>(&meta.out) {
            app["desc"] = json!(j["description"].as_str().unwrap_or(""));
            app["license"] = json!(j["licenseInfo"]["spdxId"].as_str().unwrap_or(""));
            app["homepage"] = json!(j["homepageUrl"].as_str().unwrap_or(""));
        }
        let reg = self.reg.lock().unwrap_or_else(|e| e.into_inner());
        if let Some(k) = reg.get(repo).and_then(|v| v["keyId"].as_str()) {
            app["keyId"] = json!(k);
        }
        app
    }
    fn audit_of(&self, name: &str) -> Option<Value> {
        let a = self.rd(&format!("audits/{name}.json"), Value::Null);
        if a.is_null() { None } else { Some(a) }
    }
}

fn route_extra(app: &Arc<App>, req: &Req, b: &Value, o: &mut Out) -> R<bool> {
    let (p, post) = (req.path.as_str(), req.post());
    let h = &app.home;
    match (p, post) {
        /* ===== calitate ===== */
        ("/api/drill", true) => { let n = b["n"].as_u64().unwrap_or(5).min(20) as usize; o.json(200, &crate::drill::run(&repos_of(b, "repos", 20), n)); }
        ("/api/quality/scan", true) => {
            o.stream();
            for repo in repos_of(b, "repos", 40) {
                let name = repo.split('/').nth(1).unwrap_or("").to_string(); let d = mk_tmp("q");
                let res = (|| -> Result<Value, String> {
                    clone_repo(&repo, &d.join(&name))?; let src = d.join(&name); let audit = app.audit_of(&name);
                    let facts = audit.as_ref().filter(|a| !a["facts"].is_null()).map(|a| a["facts"].clone()).unwrap_or_else(|| json!({"readme": std::fs::read_to_string(src.join("README.md")).unwrap_or_default()}));
                    let listing = quality::listing_of(&name, &facts); let comp = quality::scan_text(&json!({"title": listing["title"], "short": listing["short"], "full": listing["full"]}));
                    let mut files = vec![]; walk_html(&src, 0, &mut files);
                    let pages: Vec<Value> = files.iter().map(|f| { let mut r = quality::audit_html(&std::fs::read_to_string(f).unwrap_or_default()); r["file"] = json!(f.strip_prefix(&src).unwrap_or(f).to_string_lossy().replace('\\', "/")); r }).collect();
                    let a11y = if pages.is_empty() { Value::Null } else { json!({"score": pages.iter().map(|x| x["score"].as_i64().unwrap_or(0)).min().unwrap(), "pages": pages.iter().map(|x| json!({"file": x["file"], "score": x["score"], "findings": x["findings"]})).collect::<Vec<_>>(), "limits": pages[0]["limits"]}) };
                    let rep = json!({"repo": repo, "at": iso_ms(now_ms()), "compliance": comp, "a11y": a11y, "hasText": listing["hasText"]}); app.wr(&format!("quality/{name}.json"), &rep); Ok(rep) })();
                let _ = std::fs::remove_dir_all(&d);
                match res { Ok(rep) => { let mut e = json!({"repo": repo, "step": "calitate", "ok": true}); for (k, v) in rep.as_object().unwrap() { e[k] = v.clone(); } o.emit(&e); } Err(m) => o.emit(&json!({"repo": repo, "step": "calitate", "ok": false, "msg": m})) }
            }
            app.jr("control calitate", json!({})); o.emit(&json!({"step": "final", "ok": true }));
        }
        ("/api/privacy", true) => {
            let repo = sv_(&b["repo"]); if bad_repo(&b["repo"]) { o.json(400, &json!({"error": "Depozit invalid"})); return Ok(true); }
            let name = repo.split('/').nth(1).unwrap_or("").to_string(); let a = app.audit_of(&name); let has_facts = a.as_ref().map(|x| !x["facts"].is_null()).unwrap_or(false);
            let facts = a.as_ref().filter(|_| has_facts).map(|x| x["facts"].clone()).unwrap_or(json!({}));
            let contact: String = sv_(&b["contact"]).chars().take(120).collect(); let developer: String = sv_(&b["developer"]).chars().take(120).collect();
            if !contact.is_empty() && !is(&rx(r#"^[^\s<>"']+@[^\s<>"']+\.[^\s<>"']+$|^https?://[^\s<>"']+$"#), &contact) { o.json(400, &json!({"error": "Contactul trebuie să fie un e-mail sau o adresă web."})); return Ok(true); }
            let mut warnings: Vec<Value> = vec![]; if !has_facts { warnings.push(json!("Nu există audit pentru această aplicație (pasul 5): politica nu poate ține cont de rețea, urmăritoare sau permisiuni. Rulează auditul întâi.")); }
            let dir = h.join("privacy").join(&name); std::fs::create_dir_all(&dir)?; let mut files: Vec<Value> = vec![]; let mut complete = Value::Null;
            for lang in ["ro", "en"] { let r = quality::policy(&name, &facts, &developer, &contact, lang, &today()); let f = dir.join(if lang == "ro" { "privacy.html" } else { "privacy-en.html" }); std::fs::write(&f, r["html"].as_str().unwrap())?; files.push(json!(f.to_string_lossy()));
                if lang == "ro" { warnings.extend(r["warnings"].as_array().cloned().unwrap_or_default()); complete = r["complete"].clone(); } }
            let mut out = json!({"warnings": warnings, "files": files, "complete": complete, "dir": dir.to_string_lossy()});
            if b["publish"] == true || b["publish"].as_bool().unwrap_or(false) || (b["publish"].is_string() && !sv_(&b["publish"]).is_empty()) {
                if !has_facts { o.json(400, &json!({"error": "Rulează auditul înainte să publici politica."})); return Ok(true); }
                for (f, dest) in [("privacy.html", "docs/privacy.html"), ("privacy-en.html", "docs/privacy-en.html")] { app.put_file(&repo, dest, &std::fs::read(dir.join(f))?, "Adaugă politica de confidențialitate (PECETE)", "Actualizează politica de confidențialitate (PECETE)", None)?; }
                let owner = repo.split('/').next().unwrap_or(""); let url = format!("https://{owner}.github.io/{name}/privacy.html"); out["url"] = json!(url);
                out["warnings"].as_array_mut().unwrap().push(json!("Fișierul este în docs/privacy.html. Activează GitHub Pages (Settings → Pages → ramura principală, folderul /docs) ca adresa să funcționeze."));
                let mut ids = app.rd("policy-urls.json", json!({})); ids[&repo] = json!(url); app.wr("policy-urls.json", &ids);
            }
            app.jr("politică confidențialitate", json!({"repo": repo, "publicata": out.get("url").is_some()})); o.json(200, &out);
        }
        ("/api/incremental/plan", true) => {
            let mut heads: Vec<(String, Option<String>)> = vec![];
            for repo in repos_of(b, "repos", 300) { let r = gh(&sv(&["api", &format!("repos/{repo}/commits/HEAD"), "-q", ".sha"]), None); let s = r.out.trim().to_string(); heads.push((repo, if r.code == 0 && is(&rx(r"^[0-9a-f]{40}$"), &s) { Some(s) } else { None })); }
            let bc = quality::BuildCache::open(&h.join("built.json")); o.json(200, &json!({"plan": bc.plan(&heads, b["force"].as_bool().unwrap_or(false), "")}));
        }
        ("/api/incremental/mark", true) => {
            let mut bc = quality::BuildCache::open(&h.join("built.json")); let mut n = 0;
            for x in b["items"].as_array().cloned().unwrap_or_default().iter().take(400) { if bad_repo(&x["repo"]) || !is(&rx(r"^[0-9a-f]{40}$"), sv_(&x["sha"]).as_str()) { continue; } if bc.mark(sv_(&x["repo"]).as_str(), sv_(&x["sha"]).as_str(), now_ms()).is_ok() { n += 1; } }
            app.jr("build incremental marcat", json!({"aplicatii": n})); o.json(200, &json!({"marked": n}));
        }
        ("/api/assistant", false) => {
            let (repo, store) = (req.q("repo"), req.q("store")); if bad_repo(&json!(repo)) || !is(&rx(r"^[a-z]+$"), &store) { o.json(400, &json!({"error": "Parametri invalizi"})); return Ok(true); }
            let name = repo.split('/').nth(1).unwrap_or("").to_string(); let a = app.audit_of(&name); let prog = app.rd("progress.json", json!({}))[format!("{repo}|{store}")].clone(); let prog = if prog.is_null() { json!({}) } else { prog };
            let facts = a.as_ref().filter(|x| !x["facts"].is_null()).map(|x| x["facts"].clone());
            let listing = facts.as_ref().map(|f| quality::listing_of(&name, f)).unwrap_or(json!({}));
            let sd = h.join("screens").join(&name); let all = list_images(&sd);
            let shots_v: Vec<String> = all.iter().filter(|f| !f.to_string_lossy().contains("pictograme")).map(|f| f.to_string_lossy().to_string()).take(12).collect();
            let icon = list_images(&sd.join("pictograme")).first().map(|f| f.to_string_lossy().to_string());
            let answers = facts.as_ref().map(quality::data_safety).unwrap_or_default();
            let urls = app.rd("policy-urls.json", json!({})); let tdir = h.join("translations").join(&name);
            let tstr = tdir.to_string_lossy().to_string(); let topt = if tdir.exists() { Some(tstr.as_str()) } else { None };
            o.json(200, &quality::checklist(&repo, &store, &listing, urls[&repo].as_str(), &shots_v, icon.as_deref(), topt, &answers, &prog));
        }
        ("/api/assistant", true) => {
            if bad_repo(&b["repo"]) || !is(&rx(r"^[a-z]+$"), sv_(&b["store"]).as_str()) || !is(&rx(r"^[\w-]{1,30}$"), sv_(&b["step"]).as_str()) { o.json(400, &json!({"error": "Parametri invalizi"})); return Ok(true); }
            let mut all = app.rd("progress.json", json!({})); let k = format!("{}|{}", sv_(&b["repo"]), sv_(&b["store"])); if !all[&k].is_object() { all[&k] = json!({}); }
            let on = b["done"].as_bool().unwrap_or(false) || (b["done"].is_string() && !sv_(&b["done"]).is_empty()) || b["done"].as_f64().map(|x| x != 0.0).unwrap_or(false); all[&k][sv_(&b["step"])] = json!(on); app.wr("progress.json", &all); o.json(200, &json!({"ok": true}));
        }
        /* ===== kit de depunere, pagină de descărcări, colecție ===== */
        ("/api/submission", true) => {
            if bad_repo(&b["repo"]) { o.json(400, &json!({"error": "Depozit invalid"})); return Ok(true); }
            let name = sv_(&b["repo"]).split('/').nth(1).unwrap_or("").to_string();
            let Some(a) = app.audit_of(&name).filter(|a| !a["facts"].is_null()) else { o.json(400, &json!({"error": "Rulează mai întâi auditul (pasul 4) pentru această aplicație."})); return Ok(true) };
            let acc = app.load_acc(); let kit = quality::build_kit(&name, &a["facts"], &a["findings"], &acc["profile"], &format!("https://github.com/{}", sv_(&b["repo"])));
            let d = h.join("submission").join(&name); std::fs::create_dir_all(&d)?;
            for (f, t) in kit["files"].as_object().unwrap() { std::fs::write(d.join(f), sv_(t))?; }
            o.json(200, &json!({"dir": d.to_string_lossy(), "files": kit["files"], "warnings": kit["warnings"]}));
        }
        ("/api/rehearsal", true) => {
            if bad_repo(&b["repo"]) { o.json(400, &json!({"error": "Depozit invalid"})); return Ok(true); }
            let name = sv_(&b["repo"]).split('/').nth(1).unwrap_or("").to_string();
            let Some(a) = app.audit_of(&name).filter(|a| !a["facts"].is_null()) else { o.json(400, &json!({"error": "Rulează mai întâi auditul (pasul 4) pentru această aplicație."})); return Ok(true) };
            let store: String = if sv_(&b["store"]).is_empty() { "generic".into() } else { sv_(&b["store"]).to_string() };
            o.json(200, &crate::rehearsal::rehearse(&a, &store));
        }
        ("/api/site", true) => {
            let repos = repos_of(b, "repos", 300); o.stream(); let mut apps: Vec<Value> = vec![];
            let kid = app.key_state()["id"].clone(); { let mut r = app.reg.lock().unwrap_or_else(|e| e.into_inner()); *r = Registry::open(&h.join("registry.json")); }
            for repo in repos {
                let r = gh(&sv(&["release", "view", "-R", &repo, "--json", "tagName,assets"]), None); let rel: Option<Value> = serde_json::from_str(&r.out).ok();
                let key = app.reg.lock().unwrap_or_else(|e| e.into_inner()).get(&repo).and_then(|v| v["keyId"].as_str().map(String::from)).map(Value::from).unwrap_or(kid.clone());
                apps.push(json!({"repo": repo, "tag": rel.as_ref().map(|x| x["tagName"].clone()).unwrap_or(json!("")), "keyId": key, "assets": rel.as_ref().and_then(|x| x["assets"].as_array()).map(|a| a.iter().map(|x| json!({"name": x["name"], "url": x["url"], "size": x["size"]})).collect::<Vec<_>>()).unwrap_or_default()}));
                o.emit(&json!({"repo": repo, "step": "versiune", "ok": rel.is_some(), "msg": rel.as_ref().map(|x| sv_(&x["tagName"])).unwrap_or_else(|| "fără versiune publicată".into())}));
            }
            let revoked = app.reg.lock().unwrap_or_else(|e| e.into_inner()).revoked_list(); let dir = h.join("site"); std::fs::create_dir_all(&dir)?;
            let title: String = if sv_(&b["title"]).is_empty() { "Descărcări verificate".into() } else { sv_(&b["title"]).chars().take(80).collect() };
            std::fs::write(dir.join("index.html"), quality::build_site(&apps, &title, &revoked))?; std::fs::write(dir.join("revoked.json"), serde_json::to_string_pretty(&json!(revoked)).unwrap())?;
            o.emit(&json!({"step": "final", "ok": true, "dir": dir.to_string_lossy(), "count": apps.len()}));
        }
        ("/api/collection", true) => {
            let repos = repos_of(b, "repos", 250); if repos.is_empty() { o.json(400, &json!({"error": "Alege aplicațiile HTML."})); return Ok(true); }
            o.stream(); let tmp = mk_tmp("col"); let mut apps: Vec<(String, PathBuf, Vec<String>)> = vec![];
            for repo in &repos { let name = repo.split('/').nth(1).unwrap_or("").to_string(); let d = tmp.join(&name);
                match clone_repo(repo, &d) { Err(m) => { o.emit(&json!({"repo": repo, "step": "clonare", "ok": false, "msg": m})); continue; } Ok(_) => {} }
                let tags: Vec<String> = b["tags"][repo].as_array().map(|a| a.iter().map(|x| x.as_str().map(String::from).unwrap_or_else(|| x.to_string())).take(4).collect()).unwrap_or_default();
                apps.push((name, d, tags)); o.emit(&json!({"repo": repo, "step": "clonare", "ok": true})); }
            let title: String = if sv_(&b["title"]).is_empty() { "colectie".into() } else { sv_(&b["title"]) };
            let sl = rx(r"^-|-$").replace_all(&rx(r"[^a-z0-9]+").replace_all(&title.to_lowercase(), "-"), "").to_string(); let sl: String = sl.chars().take(40).collect(); let sl = if sl.is_empty() { "colectie".to_string() } else { sl };
            let dest = h.join("collection").join(&sl); let t: String = if sv_(&b["title"]).is_empty() { "Colecția mea".into() } else { sv_(&b["title"]).chars().take(60).collect() };
            match collection::build_collection(&apps, &dest, &t, "1.0.0") { Ok(r) => { app.jr("colecție", json!({"slug": sl, "count": r["count"]})); o.emit(&json!({"step": "final", "ok": true, "dir": dest.to_string_lossy(), "count": r["count"], "skipped": r["skipped"]})); } Err(e) => o.emit(&json!({"step": "final", "ok": false, "msg": e.0})) }
            let _ = std::fs::remove_dir_all(&tmp);
        }
        /* ===== rezultate din magazine ===== */
        ("/api/status/ids", false) => o.json(200, &app.rd("appids.json", json!({}))),
        ("/api/status/ids", true) => {
            let mut out = Map::new();
            for (repo, m) in b["ids"].as_object().cloned().unwrap_or_default() { if bad_repo(&json!(repo)) { continue; }
                let f: Map<String, Value> = m.as_object().cloned().unwrap_or_default().into_iter().filter(|(k, v)| is(&rx(r"^[a-z]+$"), k) && is(&rx(r"^[\w.\-]{1,120}$"), &raw_str(v))).map(|(k, v)| (k, json!(raw_str(&v)))).collect(); out.insert(repo, Value::Object(f)); }
            let v = Value::Object(out); app.wr("appids.json", &v); app.jr("identificatori magazine", json!({"aplicatii": v.as_object().unwrap().len()})); o.json(200, &v);
        }
        ("/api/status/install", true) => {
            o.stream(); let s = app.settings(); let mut ok = 0;
            for repo in repos_of(b, "repos", 300) {
                let mut notes = vec![]; let wf = app.workflow_content(assets::STATUS_YML, &s, &mut notes);
                let r = app.put_file(&repo, ".pecete/status.mjs", assets::STATUS_MJS.as_bytes(), "Adaugă cititorul de stare PECETE", "Actualizează cititorul de stare PECETE", None)
                    .and_then(|_| app.put_file(&repo, ".github/workflows/pecete-status.yml", wf.as_bytes(), "Adaugă citirea stării din magazine (PECETE)", "Actualizează citirea stării (PECETE)", None));
                match r { Ok(_) => { ok += 1; o.emit(&json!({"repo": repo, "step": "instalat", "ok": true, "msg": notes.join(" · ")})); } Err(e) => o.emit(&json!({"repo": repo, "step": "instalat", "ok": false, "msg": e.0})) }
            }
            app.jr("status instalat", json!({"ok": ok})); o.emit(&json!({"step": "final", "ok": true, "done": ok}));
        }
        ("/api/status/run", true) => {
            o.stream();
            for repo in repos_of(b, "repos", 300) { let r = gh(&sv(&["workflow", "run", "pecete-status.yml", "-R", &repo]), None); o.emit(&json!({"repo": repo, "step": "pornit", "ok": r.code == 0, "msg": if r.code == 0 { "Citirea a pornit; adu rezultatele peste un minut.".to_string() } else { first_line(&r) }})); }
            o.emit(&json!({"step": "final", "ok": true}));
        }
        ("/api/status/check", true) => {
            o.stream(); let manual = app.rd("appids.json", json!({})); let mut changed = 0;
            let bases: Value = std::env::var("PECETE_STORE_BASES").ok().and_then(|s| serde_json::from_str(&s).ok()).unwrap_or(json!({}));
            for repo in repos_of(b, "repos", 300) {
                let mut ids = manual[&repo].as_object().cloned().unwrap_or_default();
                let v = gh(&sv(&["variable", "list", "-R", &repo, "--json", "name,value"]), None);
                for x in serde_json::from_str::<Value>(&v.out).ok().and_then(|v| v.as_array().cloned()).unwrap_or_default() { if let Some((_, st)) = VAR_TO_STORE.iter().find(|(n, _)| x["name"] == *n) { if !sv_(&x["value"]).is_empty() && !ids.get(*st).map(|v| !sv_(v).is_empty()).unwrap_or(false) { ids.insert(st.to_string(), x["value"].clone()); } } }
                if let Some(pl) = ids.get("play").cloned().filter(|v| !sv_(v).is_empty()) { for k in ["fdroid", "izzy"] { if !ids.get(k).map(|v| !sv_(v).is_empty()).unwrap_or(false) { ids.insert(k.into(), pl.clone()); } } }
                let mut results = if ids.is_empty() { json!({}) } else { status::check_all(&Value::Object(ids), "public", &json!({}), &bases) }; let mut source = "public";
                if b["collect"].as_bool().unwrap_or(false) {
                    let ls = gh(&sv(&["run", "list", "-R", &repo, "--workflow", "pecete-status.yml", "--limit", "1", "--json", "databaseId,status,conclusion"]), None);
                    let run = serde_json::from_str::<Value>(&ls.out).ok().and_then(|v| v.get(0).cloned());
                    if let Some(run) = run.filter(|r| !r.is_null()) {
                        if run["status"] == "completed" && run["conclusion"] == "success" {
                            let d = mk_tmp("st"); let dl = gh(&sv(&["run", "download", &run["databaseId"].to_string(), "-R", &repo, "-n", "pecete-status", "-D", &d.to_string_lossy()]), None); let f = d.join("status.json");
                            if dl.code == 0 && f.exists() { if let Ok(priv_) = serde_json::from_str::<Value>(&std::fs::read_to_string(&f).unwrap_or_default()) { for (st, r) in priv_.as_object().cloned().unwrap_or_default() { if r["state"] != "unknown" || results.get(&st).is_none() { let mut r = r; r["source"] = json!("private"); results[&st] = r; } } source = "public+private"; } }
                            let _ = std::fs::remove_dir_all(&d);
                        } else { o.emit(&json!({"repo": repo, "step": "workflow", "ok": false, "msg": format!("Citirea cu credențiale: {}{}", sv_(&run["status"]), if sv_(&run["conclusion"]).is_empty() { String::new() } else { format!("/{}", sv_(&run["conclusion"])) })})); }
                    }
                }
                let ch = { let mut ro = app.ro.lock().unwrap_or_else(|e| e.into_inner()); ro.reload(); status::apply_to_rollout(&mut ro, &repo, &results, now_ms()) }; changed += ch.len();
                o.emit(&json!({"repo": repo, "step": "stare", "ok": true, "source": source, "results": results, "changed": ch}));
            }
            if changed > 0 { app.jr("stare citită din magazine", json!({"schimbari": changed})); } o.emit(&json!({"step": "final", "ok": true, "changed": changed}));
        }
        /* ===== capturi de ecran ===== */
        ("/api/shots/info", false) => o.json(200, &json!({"browser": shots::find_browser(), "presets": shots::presets()})),
        ("/api/shots", true) => {
            o.stream(); let pres = shots::presets();
            let stores: Vec<String> = match b["stores"].as_array() { Some(a) => a.iter().filter_map(|x| x.as_str()).filter(|s| !pres[*s].is_null()).map(String::from).collect(), None => vec!["play".into(), "appstore".into(), "msstore".into()] };
            if bad_repo(&b["repo"]) { o.emit(&json!({"step": "final", "ok": false, "msg": "Depozit invalid"})); return Ok(true); }
            if shots::find_browser().is_none() { o.emit(&json!({"step": "final", "ok": false, "msg": "Nu am găsit Chrome, Chromium sau Edge pe acest calculator."})); return Ok(true); }
            let repo = sv_(&b["repo"]); let name = repo.split('/').nth(1).unwrap_or("").to_string(); let d = mk_tmp("x"); let dest = h.join("screens").join(&name);
            let res: Result<(), String> = (|| {
                clone_repo(&repo, &d.join(&name))?; let src = d.join(&name); let caption: String = sv_(&b["caption"]).chars().take(80).collect();
                let mut imgs: Vec<PathBuf> = vec![];
                for rel in ["fastlane/metadata/android/ro/images/phoneScreenshots", "fastlane/metadata/android/en-US/images/phoneScreenshots", "screenshots", "docs/screenshots"] { imgs.extend(list_images(&src.join(rel)).into_iter().filter(|f| f.parent() == Some(&src.join(rel)))); }
                let html = main_html_of(&src); let files: Vec<Value>;
                if html.is_some() && b["mode"] != "images" { o.emit(&json!({"step": "captură", "ok": true, "msg": "Se fotografiază aplicația HTML…"})); files = shots::capture_app(html.as_ref().unwrap(), &dest, &stores, &caption, 1800)?; }
                else if !imgs.is_empty() { o.emit(&json!({"step": "compunere", "ok": true, "msg": format!("Se compun {} imagini din depozit…", imgs.len())})); files = shots::compose_images(&imgs[..imgs.len().min(8)], &dest, &stores, &[caption])?; }
                else { return Err("Nu am găsit nici pagină HTML, nici imagini în depozit (screenshots/, fastlane/…/phoneScreenshots). Pune acolo capturile făcute de tine și reia.".into()); }
                let icon = ["icon.png", "logo.png", "assets/icon.png", "fastlane/metadata/android/en-US/images/icon.png", "fastlane/metadata/android/ro/images/icon.png"].iter().map(|x| src.join(x)).find(|p| p.exists());
                let ics: Vec<String> = stores.iter().filter(|s| ["play", "appstore", "msstore"].contains(&s.as_str())).cloned().collect(); let (ic, generic) = shots::make_icons(icon.as_deref(), &dest.join("pictograme"), &ics)?;
                app.jr("capturi", json!({"repo": repo, "fisiere": files.len() + ic.len()}));
                o.emit(&json!({"step": "final", "ok": true, "dir": dest.to_string_lossy(), "count": files.len(), "icons": ic.len(), "genericIcon": generic, "files": files.iter().map(|f| json!({"store": f["store"], "preset": f["preset"], "w": f["w"], "h": f["h"]})).collect::<Vec<_>>()})); Ok(()) })();
            let _ = std::fs::remove_dir_all(&d); if let Err(m) = res { o.emit(&json!({"step": "final", "ok": false, "msg": m})); }
        }
        /* ===== traduceri ===== */
        ("/api/translate/config", false) => { let mut t = app.rd("translate.json", json!({})); if !t.is_object() { t = json!({}); } t["apiKey"] = json!(if sv_(&t["apiKey"]).is_empty() { "" } else { "********" }); t["langs"] = translate::langs(); o.json(200, &t); }
        ("/api/translate/config", true) => {
            let cur = app.rd("translate.json", json!({})); let cl = |v: &Value, n: usize| -> String { sv_(v).chars().take(n).collect() };
            let backend = sv_(&b["backend"]); let backend = if ["libretranslate", "ollama", "command"].contains(&backend.as_str()) { backend } else { String::new() };
            let glossary: Vec<Value> = match b["glossary"].as_array() { Some(a) => a.iter().map(|x| cl(x, 40).trim().to_string()).filter(|s| !s.is_empty()).take(200).map(|s| json!(s)).collect(), None => cur["glossary"].as_array().cloned().unwrap_or_default() };
            let n = json!({"backend": backend, "url": cl(&b["url"], 200), "model": cl(&b["model"], 60), "cmd": cl(&b["cmd"], 120), "args": b["args"].as_array().map(|a| a.iter().take(12).map(|x| json!(raw_str(x))).collect::<Vec<_>>()).unwrap_or_default(),
                "allowRemote": b["allowRemote"].as_bool().unwrap_or(false), "glossary": glossary, "apiKey": if !sv_(&b["apiKey"]).is_empty() && sv_(&b["apiKey"]) != "********" { json!(cl(&b["apiKey"], 200)) } else { json!(sv_(&cur["apiKey"])) }});
            if !sv_(&n["url"]).is_empty() && !is(&rx(r"^https?://"), sv_(&n["url"]).as_str()) { o.json(400, &json!({"error": "Adresa trebuie să înceapă cu http:// sau https://"})); return Ok(true); }
            if !sv_(&n["backend"]).is_empty() { if let Err(e) = translate::make_engine(&n) { o.json(400, &json!({"error": e})); return Ok(true); } }
            app.wr("translate.json", &n); o.json(200, &json!({"ok": true}));
        }
        ("/api/translate/test", true) => match translate::make_engine(&app.rd("translate.json", json!({}))).and_then(|e| e("Bună ziua", "ro", "en")) { Ok(t) => o.json(200, &json!({"ok": true, "sample": t.chars().take(80).collect::<String>()})), Err(e) => o.json(400, &json!({"error": e})) },
        ("/api/translate", true) => {
            o.stream();
            let res: Result<Value, String> = (|| {
                if bad_repo(&b["repo"]) { return Err("Depozit invalid".into()); } let repo = sv_(&b["repo"]); let name = repo.split('/').nth(1).unwrap_or("").to_string();
                let a = app.audit_of(&name).filter(|a| !a["facts"].is_null()).ok_or("Rulează mai întâi auditul (pasul 5) pentru această aplicație.")?;
                let cfg = app.rd("translate.json", json!({})); let eng = translate::make_engine(&cfg)?;
                let langs: Vec<String> = b["langs"].as_array().map(|l| l.iter().filter_map(|x| x.as_str()).filter(|c| translate::known_lang(c)).take(30).map(String::from).collect()).unwrap_or_default(); if langs.is_empty() { return Err("Alege limbile.".into()); }
                let from = if translate::known_lang(&sv_(&b["from"])) { sv_(&b["from"]) } else { "ro".into() }; let listing = quality::listing_of(&name, &a["facts"]);
                let mut mem = translate::Memory::open(&h.join("tm.json")); let id = format!("{}|{}", sv_(&cfg["backend"]), ["model", "cmd", "url"].iter().map(|k| sv_(&cfg[k])).find(|s| !s.is_empty()).unwrap_or_default());
                let mut g = vec![name.clone()]; g.extend(cfg["glossary"].as_array().map(|a| a.iter().map(sv_).collect::<Vec<_>>()).unwrap_or_default());
                let target: Vec<String> = langs.into_iter().filter(|l| *l != from).collect();
                let res2 = translate::translate_listing(&eng, &listing, &from, &target, &quality::limits()["play"], &g, &mut mem, &id, |l, x| o.emit(&json!({"step": "limbă", "ok": true, "lang": l, "flags": x["flags"]})))?;
                let dir = h.join("translations").join(&name); let w = translate::write_listings(&dir, &res2, &from).map_err(|e| e.0)?;
                app.jr("traduceri", json!({"repo": repo, "limbi": w["count"]}));
                Ok(json!({"step": "final", "ok": true, "dir": dir.to_string_lossy(), "count": w["count"], "skipped": w["skipped"], "warnTextless": listing["hasText"] != true})) })();
            match res { Ok(v) => o.emit(&v), Err(m) => o.emit(&json!({"step": "final", "ok": false, "msg": m})) }
        }
        /* ===== canale independente ===== */
        ("/api/channels/list", false) => o.json(200, &json!({"channels": channels::channels(), "generated": app.rd("channels.json", json!({}))})),
        ("/api/channels/coverage", true) => {
            o.stream(); let apps: Vec<Value> = repos_of(b, "repos", 120).iter().map(|r| app.release_data(r)).collect();
            let cfg = app.rd("channels.json", json!({})); let conf: Map<String, Value> = cfg.as_object().cloned().unwrap_or_default().into_iter().map(|(k, v)| (k, v["configured"].clone())).collect();
            o.emit(&json!({"step": "final", "ok": true, "coverage": channels::coverage(&apps, &Value::Object(conf))}));
        }
        ("/api/channels/generate", true) => {
            o.stream(); let mut apps = vec![]; let mut made: Vec<Value> = vec![];
            for repo in repos_of(b, "repos", 200) { let a = app.release_data(&repo); o.emit(&json!({"repo": repo, "step": "versiune", "ok": !sv_(&a["tag"]).is_empty(), "msg": if sv_(&a["tag"]).is_empty() { "fără versiune publicată".into() } else { sv_(&a["tag"]) }})); apps.push(a); }
            let mut put = |dir: &str, g: Option<Value>| { let Some(g) = g else { return }; let f = h.join("channels").join(dir).join(sv_(&g["file"])); if let Some(p) = f.parent() { let _ = std::fs::create_dir_all(p); } let _ = std::fs::write(&f, sv_(&g["content"]));
                let warn = if !sv_(&g["warn"]).is_empty() { sv_(&g["warn"]) } else if g["missingHash"] == true { "lipsește suma SHA256 (rulează semnarea)".into() } else { String::new() }; made.push(json!({"channel": dir, "file": g["file"], "warn": warn})); };
            for a in &apps { put("scoop", channels::scoop(a)); put("homebrew", channels::homebrew(a)); put("aur", channels::aur(a)); }
            let sid = sv_(&b["sourceId"]); let sname: String = if sv_(&b["sourceName"]).is_empty() { "Aplicațiile mele".into() } else { sv_(&b["sourceName"]).chars().take(60).collect() };
            put("obtainium", Some(channels::obtainium(&apps))); put("altstore", Some(channels::altstore(&apps, &sname, if is(&rx(r"^[\w.-]{3,60}$"), &sid) { Some(sid.as_str()) } else { None })));
            app.jr("canale generate", json!({"fisiere": made.len()})); o.emit(&json!({"step": "final", "ok": true, "dir": h.join("channels").to_string_lossy(), "made": made}));
        }
        ("/api/channels/install", true) => {
            o.stream(); let s = app.settings(); let which: Vec<String> = b["which"].as_array().map(|a| a.iter().filter_map(|x| x.as_str()).filter(|w| *w == "mirror" || *w == "fdroid-repo").map(String::from).collect()).unwrap_or_default();
            for repo in repos_of(b, "repos", 300) { for w in &which {
                let mut notes = vec![]; let content = app.workflow_content(assets::channel_template(w).unwrap(), &s, &mut notes);
                match app.put_file(&repo, &format!(".github/workflows/pecete-{w}.yml"), content.as_bytes(), &format!("Adaugă canalul {w} (PECETE)"), &format!("Actualizează canalul {w} (PECETE)"), None) {
                    Ok(_) => { let mut cfg = app.rd("channels.json", json!({})); if !cfg[&repo].is_object() { cfg[&repo] = json!({}); } cfg[&repo]["configured"][w.as_str()] = json!(true); app.wr("channels.json", &cfg);
                        o.emit(&json!({"repo": repo, "step": w, "ok": true, "msg": if w == "mirror" { "Adaugă secretele MIRROR_URL, MIRROR_USER, MIRROR_TOKEN în depozit." } else { "Adaugă secretele FDROID_KEYSTORE_B64 și FDROID_KEYSTORE_PASS și activează GitHub Pages (sursa: GitHub Actions)." }})); }
                    Err(e) => o.emit(&json!({"repo": repo, "step": w, "ok": false, "msg": e.0})) } } }
            o.emit(&json!({"step": "final", "ok": true}));
        }
        ("/api/channels/publish", true) => {
            o.stream(); let ch = sv_(&b["channel"]);
            let res: Result<String, String> = (|| {
                if !["scoop", "homebrew", "aur", "obtainium", "altstore"].contains(&ch.as_str()) { return Err("Canal necunoscut".into()); } if bad_repo(&b["target"]) { return Err("Depozit țintă invalid (format proprietar/nume)".into()); }
                let target = sv_(&b["target"]); let dir = h.join("channels").join(&ch); if !dir.exists() { return Err("Generează întâi fișierele.".into()); }
                if gh(&sv(&["repo", "view", &target, "--json", "name"]), None).code != 0 { let mk = gh(&sv(&["repo", "create", &target, "--public", "--description", &format!("Canal {ch} generat de PECETE")]), None); if mk.code != 0 { return Err(format!("Nu pot crea depozitul: {}", first_line(&mk))); } o.emit(&json!({"step": "depozit", "ok": true, "msg": format!("Depozit creat: {target}")})); }
                fn walk(d: &std::path::Path, base: &str, out: &mut Vec<String>) { let mut es: Vec<_> = std::fs::read_dir(d).map(|r| r.flatten().collect()).unwrap_or_default(); es.sort_by_key(|e: &std::fs::DirEntry| e.file_name()); for e in es { let n = e.file_name().to_string_lossy().to_string(); if e.file_type().map(|t| t.is_dir()).unwrap_or(false) { walk(&e.path(), &format!("{base}{n}/"), out); } else { out.push(format!("{base}{n}")); } } }
                let mut files = vec![]; walk(&dir, "", &mut files);
                for f in files { app.put_file(&target, &f, &std::fs::read(dir.join(&f)).map_err(|e| e.to_string())?, &format!("Adaugă {f}"), &format!("Actualizează {f}"), None).map_err(|e| e.0)?; o.emit(&json!({"step": "fișier", "ok": true, "msg": f})); }
                let mut cfg = app.rd("channels.json", json!({})); if !cfg["_published"].is_object() { cfg["_published"] = json!({}); } cfg["_published"][ch.as_str()] = json!(target); app.wr("channels.json", &cfg);
                app.jr("canal publicat", json!({"canal": ch, "tinta": target})); Ok(target) })();
            match res { Ok(t) => o.emit(&json!({"step": "final", "ok": true, "target": t})), Err(m) => o.emit(&json!({"step": "final", "ok": false, "msg": m})) }
        }
        _ => return Ok(false),
    }
    Ok(true)
}
fn sv_(v: &Value) -> String {
    v.as_str().unwrap_or("").to_string()
}
fn raw_str(v: &Value) -> String {
    match v {
        Value::String(s) => s.clone(),
        Value::Null => String::new(),
        o => o.to_string(),
    }
}
