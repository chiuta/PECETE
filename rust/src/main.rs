// SPDX-License-Identifier: Apache-2.0
// PECETE (Rust): semnare, verificare, audit, publicare în valuri. Fără rețea, fără urmărire.
use pecete::core;
use pecete::util::*;
use std::path::PathBuf;

fn opt(args: &mut Vec<String>, name: &str) -> Option<String> {
    let i = args.iter().position(|a| a == name)?;
    let v = args.get(i + 1).cloned();
    args.drain(i..(i + 2).min(args.len()));
    v
}
fn flag(args: &mut Vec<String>, name: &str) -> bool {
    if let Some(i) = args.iter().position(|a| a == name) {
        args.remove(i);
        true
    } else {
        false
    }
}
fn fail(m: &str) -> ! {
    eprintln!("EROARE: {m}");
    std::process::exit(1)
}
fn ok<T>(r: R<T>) -> T {
    r.unwrap_or_else(|e| fail(&e.0))
}

fn main() {
    let mut args: Vec<String> = std::env::args().skip(1).collect();
    if args.is_empty() {
        usage(0);
    }
    let cmd = args.remove(0);
    match cmd.as_str() {
        "keygen" => {
            let out = PathBuf::from(opt(&mut args, "--out").unwrap_or_else(|| ".".into()));
            let (id, pr, pu) = ok(core::keygen(&out));
            println!("Cheie generată. ID: {id}");
            println!(
                "  privată (SECRETĂ, fă copie de siguranță): {}",
                pr.display()
            );
            println!(
                "  publică (se publică în repo și pe site):  {}",
                pu.display()
            );
            println!("Pentru GitHub: pune conținutul pecete.key în secretul PECETE_KEY.");
        }
        "sign" => {
            let out = PathBuf::from(opt(&mut args, "--out").unwrap_or_else(|| ".".into()));
            let key = ok(core::load_private(opt(&mut args, "--key").as_deref()));
            let files: Vec<PathBuf> = args.iter().map(PathBuf::from).collect();
            let s = ok(core::sign_files(&key, &files, &out));
            println!(
                "Semnat {} fișier(e) cu cheia {} în {}",
                s.count,
                s.key_id,
                out.display()
            );
        }
        "verify" => {
            let Some(p) = opt(&mut args, "--pub") else {
                fail("lipsește --pub FISIER.")
            };
            let pem = std::fs::read_to_string(&p)
                .unwrap_or_else(|e| fail(&format!("nu pot citi {p}: {e}")));
            let dir = PathBuf::from(args.first().cloned().unwrap_or_else(|| ".".into()));
            let v = ok(core::verify_dir(&pem, &dir));
            for l in &v.lines {
                println!("{} {}", l.status, l.name);
            }
            if v.bad > 0 {
                fail(&format!("{} fișier(e) nu corespund.", v.bad));
            }
            println!(
                "Semnătură validă (cheia {}), toate fișierele corespund.",
                v.key_id
            );
        }
        "audit" => {
            use pecete::audit as au;
            let fix = flag(&mut args, "--fix");
            let as_json = flag(&mut args, "--json");
            let out = opt(&mut args, "--out");
            let dir = PathBuf::from(
                args.iter()
                    .filter(|a| !a.starts_with("--"))
                    .last()
                    .cloned()
                    .unwrap_or_else(|| ".".into()),
            );
            if !dir.exists() {
                fail(&format!("directorul nu există: {}", dir.display()));
            }
            let dir = std::fs::canonicalize(&dir).unwrap_or(dir);
            let name = dir
                .file_name()
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_default();
            let mut res = au::audit(&dir);
            let fixed = if fix {
                au::apply_fixes(&dir, &name, &res)
            } else {
                vec![]
            };
            if fix {
                res = au::audit(&dir);
            }
            if as_json {
                let mut v = res.json();
                let o = v.as_object_mut().unwrap();
                o.insert("name".into(), name.clone().into());
                o.insert("fixed".into(), fixed.clone().into());
                println!("{}", serde_json::to_string_pretty(&v).unwrap());
            } else {
                println!("{}", au::report(&name, &res));
                if !fixed.is_empty() {
                    println!("Fișiere adăugate:\n- {}", fixed.join("\n- "));
                }
            }
            if let Some(o) = out {
                let o = PathBuf::from(o);
                ok(std::fs::create_dir_all(&o).map_err(Into::into));
                ok(
                    std::fs::write(o.join(format!("{name}.md")), au::report(&name, &res))
                        .map_err(Into::into),
                );
                ok(std::fs::write(
                    o.join(format!("{name}.prompt.md")),
                    au::repair_prompt(&name, &res),
                )
                .map_err(Into::into));
            }
            std::process::exit(if res.findings.iter().any(|f| f.sev == "blocant") {
                2
            } else {
                0
            });
        }
        "rank" => {
            use pecete::{audit as au, rollout as ro, score};
            let store = opt(&mut args, "--store");
            let mut apps: Vec<serde_json::Value> = vec![];
            for d in args.iter().filter(|a| !a.starts_with("--")) {
                let dir = std::fs::canonicalize(d).unwrap_or_else(|_| PathBuf::from(d));
                let r = au::audit(&dir);
                let kind = ["android", "ios", "extension", "rust", "html", "node"]
                    .iter()
                    .find(|k| r.kind.contains(k))
                    .copied()
                    .unwrap_or("other");
                apps.push(serde_json::json!({"repo": dir.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default(), "kind": kind, "audit": r.json()}));
            }
            let ids: Vec<String> = match store {
                Some(s) => vec![s],
                None => {
                    let mut v: Vec<String> = vec![];
                    for a in &apps {
                        for st in ro::stores_for(a["kind"].as_str().unwrap(), false) {
                            if !v.iter().any(|x| x == st) {
                                v.push(st.to_string());
                            }
                        }
                    }
                    v
                }
            };
            for id in ids {
                let rows = score::rank(&apps, &id);
                if rows.is_empty() {
                    continue;
                }
                println!("\n{id}");
                for r in rows {
                    println!(
                        "{:>4}  {}  {}",
                        r.score,
                        r.repo,
                        r.reasons
                            .iter()
                            .skip(1)
                            .take(2)
                            .cloned()
                            .collect::<Vec<_>>()
                            .join(" ")
                    );
                }
            }
        }
        "rehearse" => {
            if args.len() < 2 {
                fail("Utilizare: pecete rehearse <audit.json> <magazin>");
            }
            let a: serde_json::Value = std::fs::read_to_string(&args[0])
                .ok()
                .and_then(|t| serde_json::from_str(&t).ok())
                .unwrap_or_else(|| fail("audit.json ilizibil"));
            println!("{}", json1(&pecete::rehearsal::rehearse(&a, &args[1])));
        }
        "drill" => {
            let n: usize = opt(&mut args, "--n")
                .and_then(|v| v.parse().ok())
                .unwrap_or(5);
            let r = pecete::drill::run(&[], n);
            println!("{}", json1(&r));
            std::process::exit(if r["ok"] == true { 0 } else { 1 });
        }
        "journal" => {
            if args.first().map(|a| a.as_str()) != Some("verify") {
                fail("Utilizare: pecete journal verify");
            }
            let r = pecete::ops::Journal::new(home().join("journal.log")).verify();
            println!("{}", json1(&r));
            std::process::exit(if r["ok"] == true { 0 } else { 1 });
        }
        "rollout" => rollout_cmd(&mut args),
        "health" => {
            let json = flag(&mut args, "--json");
            let home = home();
            let r = pecete::ops::run_health(&home, &kit_root(), &default_tz(), now_ms(), 30);
            if json {
                println!("{}", json1(&r));
            } else if r["clean"] == true {
                println!("Totul este în regulă.");
            } else {
                println!(
                    "{}",
                    r["problems"]
                        .as_array()
                        .unwrap()
                        .iter()
                        .map(|p| format!(
                            "[{}] {}",
                            p["sev"].as_str().unwrap_or(""),
                            p["msg"].as_str().unwrap_or("")
                        ))
                        .collect::<Vec<_>>()
                        .join("\n")
                );
            }
            std::process::exit(if r["ok"] == true { 0 } else { 1 });
        }
        "verifier" => {
            let Some(out) = args.first() else {
                fail("Utilizare: pecete verifier <out.html>")
            };
            ok(std::fs::write(out, pecete::verifier::verifier_html())
                .map_err(|e| pecete::util::Eroare(format!("nu pot scrie {out}: {e}"))));
            println!("Verificator offline scris în {out}");
        }
        "siglog" => {
            use pecete::siglog as sl;
            let dir = PathBuf::from(opt(&mut args, "--dir").unwrap_or_else(|| ".".into()));
            let revoked: Vec<String> = opt(&mut args, "--revoked")
                .map(|s| {
                    s.split(',')
                        .filter(|x| !x.is_empty())
                        .map(String::from)
                        .collect()
                })
                .unwrap_or_default();
            match args.first().map(|s| s.as_str()) {
                Some("add") if args.len() == 5 => {
                    let leaf = sl::Leaf {
                        repo: args[1].clone(),
                        tag: args[2].clone(),
                        key_id: args[3].clone(),
                        sums_sha256: args[4].clone(),
                        at: chrono::Utc::now().to_rfc3339(),
                    };
                    let i = ok(sl::append(&dir, &leaf));
                    let (r, n) = ok(sl::root(&dir));
                    println!("frunză #{i} adăugată; dimensiune {n}; rădăcină {r}");
                }
                Some("root") => {
                    let (r, n) = ok(sl::root(&dir));
                    println!("{r} {n}");
                }
                Some("check") => {
                    let f = ok(sl::check(&dir, &revoked));
                    for x in &f {
                        println!("{x:?}");
                    }
                    if f.is_empty() {
                        println!("fără constatări");
                    } else {
                        std::process::exit(1);
                    }
                }
                _ => fail(
                    "Utilizare: pecete siglog [--dir D] [--revoked id1,id2] add <repo> <tag> <keyId> <sumsSha256> | root | check",
                ),
            }
        }
        "selfcheck" => {
            let pubp = args.first().and_then(|f| std::fs::read_to_string(f).ok());
            let r = pecete::ops::self_check(&kit_root(), pubp.as_deref());
            println!("{}", json1(&r));
            std::process::exit(if r["ok"] == true { 0 } else { 1 });
        }
        "manifest" => {
            let key = args
                .first()
                .map(|f| ok(pecete::core::load_private(Some(f))));
            let n = ok(pecete::ops::write_manifest(&kit_root(), key.as_ref()));
            println!("MANIFEST.sha256: {n} fișiere");
        }
        "gui" => {
            let port: u16 = opt(&mut args, "--port")
                .and_then(|p| p.parse().ok())
                .unwrap_or(7733);
            let no_open = flag(&mut args, "--no-open");
            ok(pecete::gui::start(port, !no_open));
        }
        "--version" | "version" => println!("pecete {} (Rust)", env!("CARGO_PKG_VERSION")),
        _ => {
            let _ = flag(&mut args, "");
            usage(1)
        }
    }
}
fn usage(code: i32) -> ! {
    println!(
        "Utilizare: pecete keygen | sign | verify | audit | rank | rollout | health | selfcheck | gui  (vezi README.md)"
    );
    std::process::exit(code)
}

/// JSON cu indentare de un spațiu, ca `JSON.stringify(x, null, 1)` din Node.
fn json1(v: &serde_json::Value) -> String {
    use serde::Serialize;
    let mut buf = Vec::new();
    let mut ser = serde_json::Serializer::with_formatter(
        &mut buf,
        serde_json::ser::PrettyFormatter::with_indent(b" "),
    );
    v.serialize(&mut ser).unwrap();
    String::from_utf8(buf).unwrap()
}
/// Dosarul kitului: PECETE_KIT, apoi dosarul curent dacă e un kit (MANIFEST.sha256 sau pecete.mjs), apoi dosarul programului și părinții lui.
fn kit_root() -> PathBuf {
    if let Some(k) = std::env::var_os("PECETE_KIT") {
        return PathBuf::from(k);
    }
    if let Ok(c) = std::env::current_dir() {
        if c.join("MANIFEST.sha256").exists() || c.join("pecete.mjs").exists() {
            return c;
        }
    }
    if let Ok(exe) = std::env::current_exe() {
        let mut d = exe.parent().map(|p| p.to_path_buf());
        for _ in 0..5 {
            match d {
                Some(p) => {
                    if p.join("MANIFEST.sha256").exists() {
                        return p;
                    }
                    d = p.parent().map(|x| x.to_path_buf());
                }
                None => break,
            }
        }
    }
    std::env::current_dir().unwrap_or_else(|_| PathBuf::from("."))
}
fn rollout_cmd(args: &mut Vec<String>) {
    use pecete::rollout::{Rollout, execute_tick};
    let home = home();
    let halt = home.join("HALT");
    let mut r = Rollout::open(&home.join("rollout.json"), Some(&halt));
    let reason = opt(args, "--reason").unwrap_or_else(|| "oprire manuală".into());
    let execute = flag(args, "--execute");
    let sub = args
        .iter()
        .find(|a| !a.starts_with("--"))
        .cloned()
        .unwrap_or_else(|| "status".into());
    match sub.as_str() {
        "halt" => {
            ok(r.halt(true, &reason, now_ms()));
            println!("Publicarea este OPRITĂ. Reia cu: pecete rollout resume");
        }
        "resume" => {
            let _ = std::fs::remove_file(&halt);
            ok(r.halt(false, "reluat", now_ms()));
            println!("Publicarea este reluată.");
        }
        "status" => {
            let v = serde_json::json!({"progres": r.progress(), "sanatate": r.health(now_ms()), "oprit": r.kill_switch()});
            println!("{}", serde_json::to_string_pretty(&v).unwrap());
        }
        "tick" => {
            let stores: serde_json::Value =
                serde_json::from_str(pecete::assets::STORES).expect("stores.json intern");
            let mut auto = std::collections::BTreeMap::new();
            for s in stores.as_array().unwrap() {
                if let Some(t) = s["templates"].as_array().filter(|t| !t.is_empty()) {
                    auto.insert(
                        s["id"].as_str().unwrap().to_string(),
                        t.iter()
                            .filter_map(|x| x.as_str().map(String::from))
                            .collect::<Vec<_>>(),
                    );
                }
            }
            let mut run = |repo: &str, tpl: &str| -> (bool, String) {
                match std::process::Command::new("gh")
                    .args([
                        "workflow",
                        "run",
                        &format!("pecete-publish-{tpl}"),
                        "-R",
                        repo,
                    ])
                    .output()
                {
                    Ok(o) => {
                        let m = String::from_utf8_lossy(if o.stderr.is_empty() {
                            &o.stdout
                        } else {
                            &o.stderr
                        })
                        .lines()
                        .next()
                        .unwrap_or("")
                        .to_string();
                        (o.status.success(), m)
                    }
                    Err(e) => (false, e.to_string()),
                }
            };
            let t = execute_tick(&mut r, &auto, &mut run, execute, now_ms());
            let acts = t["actions"].as_array().unwrap();
            if let Some(n) = t["note"].as_str().filter(|n| !n.is_empty()) {
                println!("{n}");
            } else {
                println!(
                    "Azi ({}): {} acțiuni.",
                    t["day"].as_str().unwrap_or(""),
                    acts.iter().filter(|a| a["action"] != "wait").count()
                );
            }
            for a in acts {
                println!(
                    "- {:<10} {:<10} {}  {}",
                    a["action"].as_str().unwrap_or(""),
                    a["store"].as_str().unwrap_or(""),
                    a["repo"].as_str().unwrap_or(""),
                    a["reason"].as_str().unwrap_or("")
                );
            }
        }
        _ => {
            fail("Utilizare: pecete rollout status | tick [--execute] | halt [--reason T] | resume")
        }
    }
}
