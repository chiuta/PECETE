// SPDX-License-Identifier: Apache-2.0
//! SIMULARE: exercițiu de rotire a cheilor, doar într-un dosar temporar. Nu atinge PECETE_HOME, GitHub sau secrete.
use crate::core::{self, Registry};
use crate::crypto::*;
use crate::util::*;
use serde_json::{Value, json};
use std::time::Instant;

pub fn run(repos: &[String], n: usize) -> Value {
    let n = n.clamp(1, 20);
    let mut names: Vec<String> = repos
        .iter()
        .filter(|r| !r.trim().is_empty())
        .take(n)
        .cloned()
        .collect();
    while names.len() < n {
        names.push(format!("simulare/exemplu-{}", names.len() + 1));
    }
    let tmp = std::env::temp_dir().join(format!(
        "pecete-simulare-{}-{}",
        std::process::id(),
        rand_hex::<4>()
    ));
    let mut steps: Vec<Value> = vec![];
    let mut step = |name: &str, t: Instant, ok: bool, note: &str| {
        let mut s = json!({"name": name, "ok": ok, "ms": t.elapsed().as_secs_f64() * 1000.0});
        if !note.is_empty() {
            s["note"] = json!(note);
        }
        steps.push(s);
        ok
    };
    let res: R<()> = (|| {
        let t = Instant::now();
        std::fs::create_dir_all(&tmp)?;
        let master = generate_key();
        let mut reg = Registry::open(&tmp.join("registry.json"));
        step("dosar temporar + cheie principală nouă", t, true, "");
        let t = Instant::now();
        let mut old: Vec<(String, String, String)> = vec![];
        let mut ok = true;
        for r in &names {
            let (_, pubp) = reg.ensure(&master, r)?;
            let kid = key_id_of_pub_pem(&pubp)?;
            ok &= reg.get(r).is_some();
            old.push((r.clone(), kid, pubp));
        }
        step(
            "derivare chei pe depozit",
            t,
            ok,
            &format!("{} depozite", names.len()),
        );
        let rel = tmp.join("release");
        std::fs::create_dir_all(&rel)?;
        std::fs::write(rel.join("app.bin"), b"SIMULARE fixture release")?;
        let t = Instant::now();
        let mut all = true;
        for (r, _, _) in &old {
            let dk = derive_repo_key(&master, r, 1)?;
            let out = tmp.join("signed-old").join(r.replace('/', "_"));
            core::sign_files(&dk, &[rel.join("app.bin")], &out)?;
            std::fs::copy(rel.join("app.bin"), out.join("app.bin"))?;
            all &= out.join("SHA256SUMS.sig").exists();
        }
        step("semnare lansare fixtură (cheia veche)", t, all, "");
        let t = Instant::now();
        let mut rot: Vec<(String, String)> = vec![];
        for (r, _, _) in &old {
            let (_, pubp) = reg.rotate(&master, r, "SIMULARE")?;
            rot.push((r.clone(), pubp));
        }
        step("rotire chei (Registry::rotate)", t, true, "");
        let t = Instant::now();
        let mut ok = true;
        for ((r, _, _), (_, newpub)) in old.iter().zip(&rot) {
            let od = tmp.join("signed-old").join(r.replace('/', "_"));
            ok &= core::verify_dir(newpub, &od).is_err();
        }
        step("semnătura veche eșuează cu cheia nouă", t, ok, "");
        let t = Instant::now();
        let mut ok = true;
        for (r, newpub) in &rot {
            let dk = derive_repo_key(&master, r, 2)?;
            let out = tmp.join("signed-new").join(r.replace('/', "_"));
            core::sign_files(&dk, &[rel.join("app.bin")], &out)?;
            std::fs::copy(rel.join("app.bin"), out.join("app.bin"))?;
            ok &= core::verify_dir(newpub, &out)
                .map(|v| v.bad == 0)
                .unwrap_or(false);
        }
        step("semnătura nouă se verifică", t, ok, "");
        let t = Instant::now();
        let rv = Registry::open(&tmp.join("registry.json")).revoked_list();
        let ok = old.iter().all(|(r, kid, _)| {
            rv.iter()
                .any(|x| x["keyId"] == json!(kid) && x["repo"] == json!(r.to_lowercase()))
        });
        step("keyId vechi apare în lista revocate", t, ok, "");
        Ok(())
    })();
    if let Err(e) = res {
        steps.push(json!({"name": "eroare", "ok": false, "ms": 0.0, "note": e.0}));
    }
    let _ = std::fs::remove_dir_all(&tmp);
    let ok = steps.iter().all(|s| s["ok"] == true);
    json!({"label": "SIMULARE", "note": "SIMULARE: exercițiu într-un dosar temporar; nu s-a modificat nimic real.", "ok": ok, "steps": steps,
        "manual": ["Actualizează secretul PECETE_KEY în GitHub (la fiecare depozit rotit).", "Republică cheia publică pe site."]})
}
