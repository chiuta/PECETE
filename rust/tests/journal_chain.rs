// SPDX-License-Identifier: Apache-2.0
// Jurnalul cu lanț de hash: detectează modificări, ștergeri, reordonări; acceptă jurnale vechi, fără lanț.
use pecete::ops::Journal;
use serde_json::json;

fn tmp(n: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir().join(format!("pecete-jc-{n}-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    std::fs::create_dir_all(&d).unwrap();
    d.join("journal.log")
}
fn fill(j: &Journal, n: usize) {
    for i in 0..n {
        j.add("test", json!({"repo": format!("a/b{i}"), "i": i}));
    }
}

#[test]
fn lant_valid_si_modificari_detectate() {
    let p = tmp("a");
    let j = Journal::new(p.clone());
    fill(&j, 6);
    let v = j.verify();
    assert_eq!(v["ok"], true, "{v}");
    assert_eq!(v["chained"], 6);
    assert_eq!(v["legacy"], 0);
    let orig = std::fs::read_to_string(&p).unwrap();
    let lines: Vec<&str> = orig.lines().collect();
    // octet modificat
    std::fs::write(&p, orig.replacen("a/b2", "a/bX", 1)).unwrap();
    assert_eq!(j.verify()["ok"], false, "modificare");
    // linie ștearsă din mijloc
    let mut l = lines.clone();
    l.remove(2);
    std::fs::write(&p, l.join("\n") + "\n").unwrap();
    assert_eq!(j.verify()["ok"], false, "ștergere");
    // reordonare
    let mut l = lines.clone();
    l.swap(1, 3);
    std::fs::write(&p, l.join("\n") + "\n").unwrap();
    assert_eq!(j.verify()["ok"], false, "reordonare");
    // restaurat: valid din nou
    std::fs::write(&p, &orig).unwrap();
    assert_eq!(j.verify()["ok"], true);
}

#[test]
fn jurnal_vechi_fara_lant_este_acceptat_si_continuat() {
    let p = tmp("b");
    std::fs::write(&p, "{\"t\":\"2026-01-01T00:00:00.000Z\",\"type\":\"vechi\"}\n{\"t\":\"2026-01-02T00:00:00.000Z\",\"type\":\"vechi2\"}\n").unwrap();
    let j = Journal::new(p.clone());
    fill(&j, 3);
    let v = j.verify();
    assert_eq!(v["ok"], true, "{v}");
    assert_eq!(v["legacy"], 2);
    assert_eq!(v["chained"], 3);
    // o linie veche inserată după începutul lanțului este o problemă
    let mut t = std::fs::read_to_string(&p).unwrap();
    t.push_str("{\"t\":\"x\",\"type\":\"intrus\"}\n");
    std::fs::write(&p, t).unwrap();
    assert_eq!(j.verify()["ok"], false);
}

#[test]
fn secretele_nu_ajung_in_jurnal_si_hash_ul_se_pastreaza() {
    let p = tmp("c");
    let j = Journal::new(p.clone());
    j.add(
        "x",
        json!({"secretKey": "supersecret", "password": "p", "repo": "a/b"}),
    );
    let t = std::fs::read_to_string(&p).unwrap();
    assert!(!t.contains("supersecret") && !t.contains("\"password\""));
    assert_eq!(j.verify()["ok"], true);
}
