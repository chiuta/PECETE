// SPDX-License-Identifier: Apache-2.0
use std::process::Command;

#[test]
fn simulare_nu_atinge_registrul_real() {
    let home = std::env::temp_dir().join(format!("pecete-drill-test-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&home);
    std::fs::create_dir_all(&home).unwrap();
    let reg = home.join("registry.json");
    std::fs::write(
        &reg,
        r#"{"repos":{"real/app":{"epoch":1,"revoked":[],"keyId":"x"}}}"#,
    )
    .unwrap();
    let before = std::fs::read(&reg).unwrap();
    let out = Command::new(env!("CARGO_BIN_EXE_pecete"))
        .args(["drill", "--n", "3"])
        .env("PECETE_HOME", &home)
        .output()
        .unwrap();
    assert!(
        out.status.success(),
        "{}",
        String::from_utf8_lossy(&out.stderr)
    );
    assert_eq!(
        std::fs::read(&reg).unwrap(),
        before,
        "registrul real a fost modificat"
    );
    assert_eq!(
        std::fs::read_dir(&home).unwrap().count(),
        1,
        "fișiere noi în PECETE_HOME"
    );
    let v: serde_json::Value = serde_json::from_slice(&out.stdout).unwrap();
    assert_eq!(v["label"], "SIMULARE");
    assert_eq!(v["ok"], true);
    assert!(
        v["steps"]
            .as_array()
            .unwrap()
            .iter()
            .all(|s| s["ok"] == true)
    );
    assert_eq!(v["manual"].as_array().unwrap().len(), 2);
    // în proces: lista revocate conține keyId vechi (pasul dedicat) și nimic nu s-a scris în home
    let r = pecete::drill::run(&["a/b".into(), "c/d".into()], 2);
    assert_eq!(r["ok"], true);
    assert!(
        r["steps"].as_array().unwrap().iter().any(|s| s["name"]
            .as_str()
            .unwrap()
            .contains("revocate")
            && s["ok"] == true)
    );
    assert_eq!(std::fs::read(&reg).unwrap(), before);
}
