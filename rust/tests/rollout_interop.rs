// SPDX-License-Identifier: Apache-2.0
//! Planul de publicare din Rust trebuie să fie identic cu cel din Node (aceleași intrări → aceleași valuri).
use pecete::rollout::*;
use pecete::score;
use serde_json::{Value, json};
use std::io::Write;
use std::process::{Command, Stdio};

fn root() -> std::path::PathBuf {
    std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .to_path_buf()
}
fn node_json(code: &str, input: &Value) -> Option<Value> {
    let mut c = Command::new("node")
        .current_dir(root())
        .args(["--input-type=module", "-e", code])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .ok()?;
    c.stdin
        .take()
        .unwrap()
        .write_all(input.to_string().as_bytes())
        .unwrap();
    let o = c.wait_with_output().ok()?;
    if !o.status.success() {
        panic!("node: {}", String::from_utf8_lossy(&o.stderr));
    }
    serde_json::from_slice(&o.stdout).ok()
}
fn apps() -> Vec<Value> {
    let kinds = [
        "html",
        "rust",
        "android",
        "ios",
        "extension",
        "node",
        "other",
    ];
    (0..70).map(|i| {
        let kind = kinds[(i * 7 + i / 3) % kinds.len()];
        let mut a = json!({"repo": format!("chiuta/App{:02}{}", (i * 37) % 70, if i % 5 == 0 { "x" } else { "" }), "kind": kind, "priority": (i % 4) as f64,
            "ready": i % 9 != 0, "native": i % 3 == 0, "group": if i % 4 == 0 { "atlas".to_string() } else { kind.to_string() }});
        if i % 2 == 0 { a["audit"] = json!({"findings": [
            {"sev": if i % 6 == 0 {"blocant"} else {"avertisment"}, "stores": ["play", "fdroid"], "msg": "ceva"}, {"sev": "sugestie", "stores": ["*"], "msg": "x"}]}); }
        if i % 7 == 0 { a["sim"] = json!(0.65); a["simWith"] = json!("Alta"); }
        a
    }).collect()
}

#[test]
fn ranking_and_plan_match_node() {
    let apps = apps();
    let settings = json!({"tz": "UTC"});
    let mine = build_plan(&apps, "2026-12-14", &settings);
    let Some(theirs) = node_json(
        "import {buildPlan} from './rollout.mjs'; let s=''; for await (const c of process.stdin) s+=c; const i=JSON.parse(s); console.log(JSON.stringify(buildPlan(i.apps,i.start,i.settings)))",
        &json!({"apps": apps, "start": "2026-12-14", "settings": settings}),
    ) else {
        eprintln!("omis: fără node");
        return;
    };
    assert_eq!(
        mine["items"].as_array().unwrap().len(),
        theirs["items"].as_array().unwrap().len(),
        "număr de elemente"
    );
    assert_eq!(mine["items"], theirs["items"], "elementele planului");
    assert_eq!(mine["summary"], theirs["summary"]);
    assert_eq!(mine["endDay"], theirs["endDay"]);
    assert_eq!(mine["settings"], theirs["settings"]);
    // clasamentul pe magazin
    for st in ["play", "itch", "winget", "msstore"] {
        let m: Vec<Value> = score::rank(&apps, st).iter().map(|r| r.json()).collect();
        let n = node_json("import {rank} from './score.mjs'; let s=''; for await (const c of process.stdin) s+=c; const i=JSON.parse(s); console.log(JSON.stringify(rank(i.apps,i.store).map(r=>({repo:r.repo,kind:r.kind,group:r.group,score:r.score,reasons:r.reasons}))))", &json!({"apps": apps, "store": st})).unwrap();
        assert_eq!(Value::Array(m), n, "clasament {st}");
    }
}

#[test]
fn tick_halt_and_rejections() {
    let d = std::env::temp_dir().join(format!("pecete-rs-roll-{}", pecete::util::rand_hex::<4>()));
    std::fs::create_dir_all(&d).unwrap();
    let mut r = Rollout::open(&d.join("rollout.json"), Some(&d.join("HALT")));
    let apps = apps();
    let plan = build_plan(&apps, "2026-12-14", &json!({"tz": "UTC"}));
    r.set_plan(&plan).unwrap();
    let t0 = pecete::util::parse_iso_ms("2026-12-14T09:00:00Z").unwrap(); // luni
    let t = r.tick(t0, &Default::default());
    let acts = t["actions"].as_array().unwrap();
    assert!(!acts.is_empty());
    assert!(
        acts.iter().filter(|a| a["action"] != "wait").count() <= 6,
        "plafon global/zi"
    );
    // vineri nu se trimite nimic
    let fri = pecete::util::parse_iso_ms("2026-12-18T09:00:00Z").unwrap();
    assert!(
        r.tick(fri, &Default::default())["actions"]
            .as_array()
            .unwrap()
            .iter()
            .all(|a| a["action"] == "wait")
    );
    // întrerupătorul de urgență
    r.halt(true, "test", t0).unwrap();
    assert!(
        r.tick(t0, &Default::default())["note"]
            .as_str()
            .unwrap()
            .starts_with("OPRIT")
    );
    r.halt(false, "", t0).unwrap();
    assert!(!r.kill_switch());
    // mai multe respingeri → oprire globală
    let keys: Vec<(String, String)> = r.s["items"]
        .as_object()
        .unwrap()
        .values()
        .take(7)
        .map(|i| {
            (
                i["repo"].as_str().unwrap().into(),
                i["store"].as_str().unwrap().into(),
            )
        })
        .collect();
    for (repo, st) in &keys {
        r.record(repo, st, "rejected", "test", t0).unwrap();
    }
    assert_eq!(r.health(t0)["global"]["halted"], true);
    // un avertisment de cont oprește tot
    let mut r2 = Rollout::open(&d.join("r2.json"), None);
    r2.set_plan(&plan).unwrap();
    let (repo, st) = {
        let i = r2.s["items"].as_object().unwrap().values().next().unwrap();
        (
            i["repo"].as_str().unwrap().to_string(),
            i["store"].as_str().unwrap().to_string(),
        )
    };
    r2.record(&repo, &st, "warning", "", t0).unwrap();
    assert!(r2.kill_switch());
    assert!(r2.record("nu/exista", "x", "live", "", t0).is_err());
}
