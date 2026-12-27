// SPDX-License-Identifier: Apache-2.0
//! Integritatea kitului, clasificarea eșecurilor, memento, sănătate, copii de rezervă.
use crate::crypto::*;
use crate::seal;
use crate::util::*;
use fancy_regex::Regex;
use serde_json::{Value, json};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

fn re(p: &str) -> Regex {
    Regex::new(p).expect("regex intern invalid")
}

// ---------- selfcheck / MANIFEST.sha256 ----------
fn kit_files(root: &Path) -> Vec<String> {
    fn walk(root: &Path, d: &Path, acc: &mut Vec<String>) {
        let Ok(rd) = std::fs::read_dir(d) else { return };
        for e in rd.flatten() {
            let Ok(ft) = e.file_type() else { continue };
            let name = e.file_name().to_string_lossy().to_string();
            if ft.is_symlink()
                || [".git", "node_modules", "examples", "target"].contains(&name.as_str())
            {
                continue;
            }
            let p = e.path();
            if ft.is_dir() {
                walk(root, &p, acc);
            } else if name != "MANIFEST.sha256" && name != "MANIFEST.sha256.sig" {
                acc.push(
                    p.strip_prefix(root)
                        .unwrap()
                        .to_string_lossy()
                        .replace('\\', "/"),
                );
            }
        }
    }
    let mut v = Vec::new();
    walk(root, root, &mut v);
    v.sort();
    v
}
pub fn write_manifest(root: &Path, key: Option<&ed25519_dalek::SigningKey>) -> R<usize> {
    let lines: String = kit_files(root)
        .iter()
        .map(|f| {
            Ok(format!(
                "{}  {f}\n",
                sha256_hex(&std::fs::read(root.join(f))?)
            ))
        })
        .collect::<R<String>>()?;
    std::fs::write(root.join("MANIFEST.sha256"), &lines)?;
    if let Some(k) = key {
        std::fs::write(root.join("MANIFEST.sha256.sig"), sign(k, lines.as_bytes()))?;
    }
    Ok(lines.trim().lines().count())
}
pub fn self_check(root: &Path, pub_pem: Option<&str>) -> Value {
    let mp = root.join("MANIFEST.sha256");
    let Ok(txt) = std::fs::read_to_string(&mp) else {
        return json!({"ok": false, "error": "Lipsește MANIFEST.sha256 (kit nelansat oficial).", "changed": [], "missing": [], "extra": []});
    };
    let line = re(r"^([0-9a-f]{64})  (.+)$");
    let mut want: BTreeMap<String, String> = BTreeMap::new();
    for l in txt.trim().lines() {
        if let Ok(Some(c)) = line.captures(l) {
            want.insert(c[2].to_string(), c[1].to_string());
        }
    }
    let have = kit_files(root);
    let (mut changed, mut missing) = (vec![], vec![]);
    for (f, h) in &want {
        if !have.contains(f) {
            missing.push(f.clone());
        } else if std::fs::read(root.join(f))
            .map(|b| sha256_hex(&b) != *h)
            .unwrap_or(true)
        {
            changed.push(f.clone());
        }
    }
    let extra: Vec<&String> = have.iter().filter(|f| !want.contains_key(*f)).collect();
    let mut sig = "nesemnat";
    if let (Ok(s), Some(p)) = (
        std::fs::read_to_string(root.join("MANIFEST.sha256.sig")),
        pub_pem,
    ) {
        sig = match load_pub(p) {
            Ok(k) if verify(&k, txt.as_bytes(), s.trim()) => "valid",
            _ => "INVALID",
        };
    }
    json!({"ok": changed.is_empty() && missing.is_empty() && sig != "INVALID", "changed": changed, "missing": missing, "extra": extra, "signature": sig, "files": want.len()})
}

// ---------- retry ----------
pub struct Failure {
    pub kind: &'static str,
    pub retryable: bool,
    pub reason: String,
}
pub fn classify_failure(log: &str) -> Failure {
    let chars: Vec<char> = log.chars().collect();
    let s: String = chars[chars.len().saturating_sub(60000)..].iter().collect();
    if s.trim().is_empty() {
        return Failure {
            kind: "unknown",
            retryable: false,
            reason: "jurnal gol: nu pot spune dacă e trecător".into(),
        };
    }
    let first = |pats: &[&str]| -> Option<String> {
        for p in pats {
            if let Ok(Some(m)) = re(p).find(&s) {
                return Some(m.as_str().to_string());
            }
        }
        None
    };
    let cut = |t: String, n: usize| t.chars().take(n).collect::<String>();
    if let Some(m) = first(&[
        r"(?i)error: (could not compile|aborting due to)",
        r"(?i)compilation (failed|error)",
        r"(?i)FAILURE: Build failed",
        r"(?i)BUILD FAILED",
        r"SyntaxError|TypeError|ReferenceError",
        r"npm ERR! (code E(?!AI_AGAIN|CONNRESET|TIMEDOUT))",
        r"(?i)tests? failed",
        r"(?i)\bnot found: .*(keystore|secret)",
        r"(?i)Bad credentials|Invalid (signature|credentials)|401|403|unauthori[sz]ed|forbidden",
        r"(?i)missing secret|secret .* (is )?(not set|empty)",
        r"Process completed with exit code (?!1\b)\d+",
    ]) {
        return Failure {
            kind: "code",
            retryable: false,
            reason: format!(
                "pare eroare reală (cod, credențiale sau configurare): {}",
                cut(m, 80)
            ),
        };
    }
    if let Some(m) = first(&[
        r"(?i)rate limit",
        r"\b429\b",
        r"(?i)too many requests",
        r"(?i)secondary rate",
        r"(?i)abuse detection",
    ]) {
        return Failure {
            kind: "rate",
            retryable: true,
            reason: format!("limită de cereri: {m}"),
        };
    }
    if let Some(m) = first(&[
        r"(?i)ECONNRESET",
        r"(?i)ETIMEDOUT",
        r"(?i)EAI_AGAIN",
        r"(?i)ENOTFOUND",
        r"(?i)socket hang up",
        r"(?i)TLS handshake timeout",
        r"(?i)Could not resolve host",
        r"(?i)Connection (timed out|reset|refused)",
        r"(?i)Bad Gateway|Service Unavailable|Gateway Time-?out",
        r"(?i)Unable to (download|connect)",
        r"(?i)network (error|is unreachable)",
        r"(?i)The operation was canceled",
        r"(?i)Received request to deprovision",
        r"(?i)runner.*(lost communication|shutdown)",
    ]) {
        return Failure {
            kind: "network",
            retryable: true,
            reason: format!("problemă de rețea sau de infrastructură: {}", cut(m, 80)),
        };
    }
    Failure {
        kind: "unknown",
        retryable: false,
        reason: "cauză neclară: citește jurnalul workflow-ului".into(),
    }
}
/// `tries`: {cheie: {n, at}}. Cel mult `max` reîncercări, la cel puțin 10 minute distanță.
pub fn can_retry(
    tries: &Value,
    key: &str,
    max: u64,
    now: i64,
    min_gap_ms: i64,
) -> Result<(), String> {
    let t = &tries[key];
    let n = t["n"].as_u64().unwrap_or(0);
    let at = t["at"].as_i64().unwrap_or(0);
    if n >= max {
        return Err(format!("s-au făcut deja {n} reîncercări"));
    }
    if now - at < min_gap_ms {
        return Err("ultima reîncercare e prea recentă".into());
    }
    Ok(())
}

// ---------- memento ----------
pub fn memento_suggested() -> Value {
    json!([
 {"title":"Cheia API App Store Connect","repeatDays":365,"note":"Cheile API nu expiră singure, dar rotește-le anual și revocă-le pe cele vechi."},
 {"title":"Certificat de distribuție Apple","repeatDays":365,"note":"Certificatele Apple expiră după un an. Fără el nu poți trimite versiuni noi."},
 {"title":"Abonamentul Apple Developer","repeatDays":365,"note":"Dacă expiră, aplicațiile sunt scoase din magazin."},
 {"title":"Cheia contului de serviciu Google Play","repeatDays":365,"note":"Rotește cheia JSON anual și actualizează secretul din GitHub."},
 {"title":"Secretul aplicației Azure AD (Microsoft Store)","repeatDays":365,"note":"Secretele Azure au termen de cel mult 24 de luni; verifică data reală în portal."},
 {"title":"Rotirea cheii de semnare PECETE","repeatDays":365,"note":"Pasul 10, secțiunea chei: rotește cheia pe aplicație."},
 {"title":"Test de restaurare a copiei de rezervă","repeatDays":90,"note":"Restaurează copia pe un folder gol (previzualizare) ca să știi că parola și fișierul merg."},
 {"title":"Reînnoire domeniu (chiuta.ro, trom.tf, peertube.ro etc.)","repeatDays":365,"note":"Politica de confidențialitate și paginile de descărcare depind de domeniu."},
 {"title":"Verificare manuală a regulilor magazinelor","repeatDays":90,"note":"Limitele din PECETE sunt euristici; regulile reale se schimbă."}])
}

pub struct Memento {
    pub path: PathBuf,
    pub d: Value,
}
impl Memento {
    pub fn open(path: &Path) -> Memento {
        let mut d: Value = std::fs::read_to_string(path)
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or(json!({"items": []}));
        if !d["items"].is_array() {
            d["items"] = json!([]);
        }
        Memento {
            path: path.into(),
            d,
        }
    }
    fn save(&self) -> R<()> {
        write_atomic(
            &self.path,
            serde_json::to_string_pretty(&self.d)?.as_bytes(),
            false,
        )
    }
    fn items(&mut self) -> &mut Vec<Value> {
        self.d["items"].as_array_mut().unwrap()
    }
    pub fn add(&mut self, title: &str, due: &str, repeat_days: i64, note: &str) -> R<Value> {
        if day_num(due).is_none() || due.len() != 10 {
            return err("Data trebuie să fie AAAA-LL-ZZ");
        }
        let title: String = title.trim().chars().take(120).collect();
        if title.is_empty() {
            return err("Lipsește titlul");
        }
        let it = json!({"id": rand_hex::<4>(), "title": title, "due": due, "repeatDays": repeat_days.clamp(0, 3650), "note": note.chars().take(300).collect::<String>()});
        self.items().push(it.clone());
        self.save()?;
        Ok(it)
    }
    pub fn remove(&mut self, id: &str) -> R<()> {
        self.items().retain(|i| i["id"] != id);
        self.save()
    }
    pub fn done(&mut self, id: &str, today: &str) -> R<Value> {
        let Some(i) = self.items().iter().position(|i| i["id"] == id) else {
            return err("Nu există");
        };
        let rep = self.items()[i]["repeatDays"].as_i64().unwrap_or(0);
        let it = if rep > 0 {
            let due = self.items()[i]["due"].as_str().unwrap_or(today).to_string();
            let base = if today > due.as_str() {
                today.to_string()
            } else {
                due
            };
            let n = add_days(&base, rep);
            let e = &mut self.items()[i];
            e["due"] = json!(n);
            e["lastDone"] = json!(today);
            e.clone()
        } else {
            self.items().remove(i)
        };
        self.save()?;
        Ok(it)
    }
    pub fn status(&self, today: &str, lead: i64) -> Vec<Value> {
        let t = day_num(today).unwrap_or(0);
        let mut v: Vec<Value> = self.d["items"]
            .as_array()
            .unwrap()
            .iter()
            .map(|i| {
                let left = day_num(i["due"].as_str().unwrap_or("")).unwrap_or(0) - t;
                let mut o = i.clone();
                o["left"] = json!(left);
                o["state"] = json!(if left < 0 {
                    "expirat"
                } else if left <= lead {
                    "curând"
                } else {
                    "ok"
                });
                o
            })
            .collect();
        v.sort_by_key(|i| i["left"].as_i64().unwrap_or(0));
        v
    }
}

// ---------- sănătate ----------
pub fn mark_backup(home: &Path, now: i64) {
    let _ = std::fs::write(
        home.join("backup-at.json"),
        json!({"at": iso_ms(now)}).to_string(),
    );
}
pub fn run_health(home: &Path, root: &Path, tz: &str, now: i64, backup_max_days: i64) -> Value {
    let mut p: Vec<Value> = vec![];
    let pubp = std::fs::read_to_string(home.join("pecete.pub")).ok();
    let r = self_check(root, pubp.as_deref());
    if let Some(e) = r["error"].as_str() {
        p.push(json!({"id":"selfcheck","sev":"avertisment","msg": format!("Verificarea kitului: {e}")}));
    } else if r["ok"] != true {
        let (c, m) = (
            r["changed"].as_array().unwrap(),
            r["missing"].as_array().unwrap(),
        );
        let sample: Vec<&str> = c
            .iter()
            .chain(m.iter())
            .take(3)
            .filter_map(|v| v.as_str())
            .collect();
        p.push(json!({"id":"selfcheck","sev":"grav","msg": format!("Fișiere ale kitului s-au schimbat: {} modificate, {} lipsă ({}).", c.len(), m.len(), sample.join(", "))}));
    }
    let today = local_day(now, tz);
    for i in Memento::open(&home.join("memento.json")).status(&today, 30) {
        let (id, left, title) = (
            i["id"].as_str().unwrap_or(""),
            i["left"].as_i64().unwrap_or(0),
            i["title"].as_str().unwrap_or(""),
        );
        match i["state"].as_str() {
            Some("expirat") => p.push(json!({"id": format!("memento:{id}"), "sev":"grav", "msg": format!("Termen depășit de {} zile: {title}", -left)})),
            Some("curând") => p.push(json!({"id": format!("memento:{id}"), "sev":"avertisment", "msg": format!("Peste {left} zile: {title}")})),
            _ => {}
        }
    }
    if home.join("pecete.key").exists() && !home.join("pecete.key.enc").exists() {
        p.push(json!({"id":"key-plain","sev":"avertisment","msg":"Cheia de semnare este necriptată pe disc (pasul 10)."}));
    }
    let bk = std::fs::read_to_string(home.join("backup-at.json"))
        .ok()
        .and_then(|s| serde_json::from_str::<Value>(&s).ok())
        .and_then(|v| v["at"].as_str().and_then(parse_iso_ms));
    if home.join("pecete.pub").exists() {
        match bk {
            None => p.push(json!({"id":"backup","sev":"avertisment","msg":"Nu ai făcut nicio copie de rezervă (pasul 10)."})),
            Some(b) if (now - b) / DAY_MS > backup_max_days => p.push(json!({"id":"backup","sev":"avertisment","msg": format!("Ultima copie de rezervă e veche de {} zile.", (now - b) / DAY_MS)})),
            _ => {}
        }
    }
    json!({"ok": !p.iter().any(|x| x["sev"] == "grav"), "clean": p.is_empty(), "problems": p, "at": iso_ms(now)})
}

// ---------- copie de rezervă ----------
fn safe_rel(rel: &str) -> bool {
    let ok_name = |n: &str| {
        !n.is_empty()
            && !n.chars().all(|c| c == '.')
            && n.chars()
                .all(|c| c.is_alphanumeric() || c == '_' || c == '.' || c == '-')
    };
    let parts: Vec<&str> = rel.split('/').collect();
    match parts.as_slice() {
        [n] => ok_name(n),
        ["audits", n] | ["fp", n] => ok_name(n),
        _ => false,
    }
}
fn skipped(n: &str) -> bool {
    n == "HALT" || n.starts_with(".tmp")
}
pub fn list_state(home: &Path) -> Vec<String> {
    let mut out = vec![];
    let walk = |d: &Path, base: &str, out: &mut Vec<String>| {
        let Ok(rd) = std::fs::read_dir(d) else { return };
        for e in rd.flatten() {
            let Ok(ft) = e.file_type() else { continue };
            if ft.is_symlink() || !ft.is_file() {
                continue;
            }
            let n = e.file_name().to_string_lossy().to_string();
            let rel = format!("{base}{n}");
            if safe_rel(&rel) && !skipped(&n) {
                out.push(rel);
            }
        }
    };
    walk(home, "", &mut out);
    for sub in ["audits", "fp"] {
        walk(&home.join(sub), &format!("{sub}/"), &mut out);
    }
    out.sort();
    out
}
pub fn make_backup(home: &Path, pass: &str) -> R<(String, usize)> {
    let mut files = serde_json::Map::new();
    let mut bytes = 0usize;
    for rel in list_state(home) {
        let b = std::fs::read(home.join(&rel))?;
        bytes += b.len();
        if bytes > 80_000_000 {
            return err("Starea depășește 80 MB.");
        }
        files.insert(rel, json!(b64(&b)));
    }
    let n = files.len();
    let payload = json!({"kind":"pecete-backup","v":1,"at": iso_ms(now_ms()),"files": files});
    Ok((
        seal::seal(serde_json::to_string(&payload)?.as_bytes(), pass)?,
        n,
    ))
}
/// Plan de restaurare; scrie fișierele doar cu `apply`. Un fișier diferit e „conflict” fără `overwrite`.
pub fn restore_backup(
    home: &Path,
    text: &str,
    pass: &str,
    apply: bool,
    overwrite: bool,
) -> R<Value> {
    let o: Value = serde_json::from_slice(&seal::unseal(text, pass)?)?;
    if o["kind"] != "pecete-backup" {
        return err("Nu este o copie PECETE.");
    }
    let mut plan = vec![];
    let mut writes: Vec<(PathBuf, Vec<u8>, bool)> = vec![];
    // faza 1: decodăm și validăm TOT, fără a scrie nimic
    for (rel, v) in o["files"].as_object().cloned().unwrap_or_default() {
        if !safe_rel(&rel) {
            plan.push(json!({"rel": rel, "action": "ignorat (nume nepermis)"}));
            continue;
        }
        let p = home.join(&rel);
        let data = unb64(v.as_str().unwrap_or(""))
            .map_err(|_| Eroare(format!("Fișier corupt în copie: {rel}")))?;
        let cur = std::fs::read(&p).ok();
        let exists = cur.is_some();
        let same = cur.as_deref() == Some(&data[..]);
        let action = if !exists {
            "nou"
        } else if same {
            "identic"
        } else if overwrite {
            "suprascris"
        } else {
            "conflict"
        };
        plan.push(json!({"rel": rel, "action": action}));
        if !exists || (overwrite && !same) {
            writes.push((p, data, exists));
        }
    }
    // faza 2: scriem, păstrând .bak pentru fișierele suprascrise; la eșec readucem ce s-a scris deja
    if apply {
        let mut done: Vec<(PathBuf, bool)> = vec![];
        for (p, data, exists) in &writes {
            let r = (|| -> R<()> {
                if *exists {
                    let mut b = p.as_os_str().to_owned();
                    b.push(".bak");
                    std::fs::copy(p, PathBuf::from(b))?;
                }
                write_atomic(p, data, true)
            })();
            if let Err(e) = r {
                for (q, ex) in done.iter().rev() {
                    if *ex {
                        let mut b = q.as_os_str().to_owned();
                        b.push(".bak");
                        let _ = std::fs::rename(PathBuf::from(b), q);
                    } else {
                        let _ = std::fs::remove_file(q);
                    }
                }
                return Err(e);
            }
            done.push((p.clone(), *exists));
        }
    }
    Ok(json!({"at": o["at"], "plan": plan}))
}

// ---------- jurnal de audit (JSON pe linii, fără secrete) ----------
static JOURNAL_LOCK: Mutex<()> = Mutex::new(());
pub struct Journal {
    pub path: PathBuf,
}
impl Journal {
    pub fn new(path: PathBuf) -> Journal {
        Journal { path }
    }
    pub fn add(&self, typ: &str, data: Value) {
        let secret = re(r"(?i)pass|secret|token|key|jks|json|b64");
        let _ = (|| -> R<()> {
            if let Some(d) = self.path.parent() {
                std::fs::create_dir_all(d)?;
            }
            let _g = JOURNAL_LOCK.lock().unwrap_or_else(|e| e.into_inner());
            let (prev, seq) = self.head_line();
            if std::fs::metadata(&self.path)
                .map(|m| m.len() > 5_000_000)
                .unwrap_or(false)
            {
                let mut b = self.path.as_os_str().to_owned();
                b.push(".1");
                let _ = std::fs::rename(&self.path, PathBuf::from(b));
            }
            let mut e = json!({"t": iso_ms(now_ms()), "type": typ, "seq": seq + 1, "prev": prev});
            if let Some(o) = data.as_object() {
                for (k, v) in o {
                    if v.is_null() || secret.is_match(k).unwrap_or(false) {
                        continue;
                    }
                    e[k] = match v {
                        Value::String(s) => json!(s.chars().take(300).collect::<String>()),
                        o => o.clone(),
                    };
                }
            }
            use std::io::Write;
            let mut f = std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(&self.path)?;
            writeln!(f, "{e}")?;
            secure(&self.path);
            Ok(())
        })();
    }
    /// Ultima linie nevidă: (sha256 al liniei, seq-ul ei). Fără jurnal sau fără seq: (zero, 0).
    fn head_line(&self) -> (String, u64) {
        use std::io::{Read, Seek, SeekFrom};
        let Ok(mut f) = std::fs::File::open(&self.path) else {
            return ("0".repeat(64), 0);
        };
        let len = f.metadata().map(|m| m.len()).unwrap_or(0);
        let from = len.saturating_sub(65536);
        let mut buf = Vec::new();
        if f.seek(SeekFrom::Start(from)).is_err() || f.read_to_end(&mut buf).is_err() {
            return ("0".repeat(64), 0);
        }
        let t = String::from_utf8_lossy(&buf).to_string();
        match t.lines().rev().find(|l| !l.trim().is_empty()) {
            Some(l) => {
                let seq = serde_json::from_str::<Value>(l)
                    .ok()
                    .and_then(|v| v["seq"].as_u64())
                    .unwrap_or(0);
                (crate::crypto::sha256_hex(l.as_bytes()), seq)
            }
            None => ("0".repeat(64), 0),
        }
    }
    /// Verifică lanțul de hash. Liniile vechi, fără `prev`, sunt acceptate doar înaintea primei linii înlănțuite.
    /// Detectează modificări, ștergeri și reordonări; nu poate dovedi autorul (cine are acces la fișier poate rescrie tot lanțul).
    pub fn verify(&self) -> Value {
        let t = std::fs::read_to_string(&self.path).unwrap_or_default();
        let (mut legacy, mut chained, mut last_hash, mut last_seq, mut bad): (
            u64,
            u64,
            Option<String>,
            u64,
            Option<Value>,
        ) = (0, 0, None, 0, None);
        let mut seen_chain = false;
        for (i, l) in t.lines().enumerate().filter(|(_, l)| !l.trim().is_empty()) {
            let v: Option<Value> = serde_json::from_str(l).ok();
            let Some(v) = v else {
                bad = Some(json!({"line": i + 1, "why": "linie ilizibilă"}));
                break;
            };
            if v["prev"].is_null() {
                if seen_chain {
                    bad = Some(
                        json!({"line": i + 1, "why": "linie fără lanț după începutul lanțului"}),
                    );
                    break;
                }
                legacy += 1;
                last_hash = Some(crate::crypto::sha256_hex(l.as_bytes()));
                continue;
            }
            let (prev, seq) = (
                v["prev"].as_str().unwrap_or(""),
                v["seq"].as_u64().unwrap_or(0),
            );
            if let Some(h) = &last_hash {
                if prev != h {
                    bad = Some(
                        json!({"line": i + 1, "why": "hash-ul liniei precedente nu se potrivește (linie modificată, ștearsă sau mutată)"}),
                    );
                    break;
                }
            } else if prev != "0".repeat(64) {
                // primul rând al unui fișier rotit: se leagă de ultima linie din jurnalul vechi (.1), dacă există
                let mut b = self.path.as_os_str().to_owned();
                b.push(".1");
                let old = std::fs::read_to_string(PathBuf::from(b)).unwrap_or_default();
                if let Some(ol) = old.lines().rev().find(|x| !x.trim().is_empty()) {
                    if crate::crypto::sha256_hex(ol.as_bytes()) != prev {
                        bad = Some(
                            json!({"line": i + 1, "why": "nu se leagă de jurnalul rotit (.1)"}),
                        );
                        break;
                    }
                }
            }
            if seen_chain && seq != last_seq + 1 {
                bad = Some(json!({"line": i + 1, "why": "numărul de ordine nu este consecutiv"}));
                break;
            }
            seen_chain = true;
            chained += 1;
            last_seq = seq;
            last_hash = Some(crate::crypto::sha256_hex(l.as_bytes()));
        }
        json!({"ok": bad.is_none(), "legacy": legacy, "chained": chained, "headSeq": last_seq, "headHash": last_hash, "problem": bad,
               "limits": "Detectează modificări, ștergeri și reordonări în fișier. Nu dovedește cine a scris și nu oprește pe cineva cu acces la fișier să rescrie tot lanțul; păstrează separat valoarea headHash."})
    }
    pub fn tail(&self, n: usize) -> Vec<Value> {
        let t = std::fs::read_to_string(&self.path).unwrap_or_default();
        let l: Vec<&str> = t.trim().lines().collect();
        l[l.len().saturating_sub(n)..]
            .iter()
            .filter_map(|x| serde_json::from_str(x).ok())
            .collect()
    }
    pub fn raw(&self) -> String {
        std::fs::read_to_string(&self.path).unwrap_or_default()
    }
}
/// Notificare pe desktop (nu aruncă niciodată). Notificările ntfy nu sunt portate: cer un client TLS, pe care varianta Rust nu-l include.
pub fn notify_desktop(cfg: &Value, title: &str, message: &str) -> Value {
    let mut desktop = false;
    if cfg["desktop"] == true {
        let (c, a): (&str, Vec<String>) = if cfg!(target_os = "macos") {
            (
                "osascript",
                vec![
                    "-e".into(),
                    format!(
                        "display notification {} with title {}",
                        serde_json::to_string(message).unwrap(),
                        serde_json::to_string(title).unwrap()
                    ),
                ],
            )
        } else if cfg!(windows) {
            ("powershell", vec!["-NoProfile".into(), "-Command".into(), "[reflection.assembly]::loadwithpartialname('System.Windows.Forms')|Out-Null;$n=New-Object System.Windows.Forms.NotifyIcon;$n.Icon=[System.Drawing.SystemIcons]::Information;$n.Visible=$true;$n.ShowBalloonTip(8000,$env:PECETE_NOTIFY_TITLE,$env:PECETE_NOTIFY_MSG,[System.Windows.Forms.ToolTipIcon]::Warning)".into()])
        } else {
            ("notify-send", vec![title.into(), message.into()])
        };
        desktop = std::process::Command::new(c)
            .args(a)
            .env("PECETE_NOTIFY_TITLE", title)
            .env("PECETE_NOTIFY_MSG", message)
            .stdin(std::process::Stdio::null())
            .stdout(std::process::Stdio::null())
            .stderr(std::process::Stdio::null())
            .spawn()
            .is_ok();
    }
    // ntfy: adresa și subiectul pot veni ca ntfyUrl/ntfyTopic (cum le salvează interfața) sau ca ntfy.url/ntfy.topic
    let url = cfg["ntfyUrl"]
        .as_str()
        .or(cfg["ntfy"]["url"].as_str())
        .unwrap_or("");
    let topic = cfg["ntfyTopic"]
        .as_str()
        .or(cfg["ntfy"]["topic"].as_str())
        .unwrap_or("");
    let mut ntfy = false;
    if !url.is_empty()
        && !topic.is_empty()
        && (url.starts_with("http://") || url.starts_with("https://"))
        && topic.len() <= 64
        && topic
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || c == '_' || c == '-')
    {
        let ttl: String = title
            .chars()
            .map(|c| if (' '..='~').contains(&c) { c } else { '?' })
            .collect();
        ntfy = crate::net::send(
            "POST",
            &format!("{}/{topic}", url.trim_end_matches('/')),
            &[("Title", ttl.as_str()), ("Priority", "high")],
            message,
            8,
        )
        .map(|r| (200..300).contains(&r.status))
        .unwrap_or(false);
    }
    json!({"desktop": desktop, "ntfy": ntfy})
}
