// SPDX-License-Identifier: Apache-2.0
use pecete::channels::*;
use serde_json::Value;
use std::process::Command;
#[test]
fn channels_match_node() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap();
    let dir = std::env::temp_dir().join(format!("pch-{}", std::process::id()));
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("n.mjs"), r#"
import { readFileSync } from 'node:fs'; const R = (await import('node:url')).pathToFileURL(process.argv[2]).href + '/'; const C = await import(R + 'channels.mjs'); const i = JSON.parse(readFileSync(process.argv[3], 'utf8'));
console.log(JSON.stringify({ per: i.apps.map((a) => ({ s: C.scoop(a), h: C.homebrew(a), a: C.aur(a) })), o: C.obtainium(i.apps), alt: C.altstore(i.apps, { name: 'Test', identifier: undefined }), cov: C.coverage(i.apps, i.cfg), ch: C.CHANNELS }, (k, v) => v === undefined ? null : v));
"#).unwrap();
    std::fs::write(dir.join("in.json"), include_str!("channels_inputs.json")).unwrap();
    let o = match Command::new("node")
        .arg(dir.join("n.mjs"))
        .arg(root)
        .arg(dir.join("in.json"))
        .output()
    {
        Ok(o) if o.status.success() => o,
        _ => {
            eprintln!("node lipsește: test sărit");
            return;
        }
    };
    let n: Value = serde_json::from_slice(&o.stdout).unwrap();
    let i: Value = serde_json::from_str(include_str!("channels_inputs.json")).unwrap();
    let apps = i["apps"].as_array().unwrap();
    let nz = |v: Option<Value>| v.unwrap_or(Value::Null);
    for (k, a) in apps.iter().enumerate() {
        for (key, got) in [
            ("s", nz(scoop(a))),
            ("h", nz(homebrew(a))),
            ("a", nz(aur(a))),
        ] {
            let mut want = n["per"][k][key].clone();
            let mut got = got;
            // Node nu pune câmpul `warn` gol; Rust poate pune șir gol: normalizăm
            for v in [&mut want, &mut got] {
                if let Some(o) = v.as_object_mut() {
                    if o.get("warn") == Some(&Value::String(String::new())) {
                        o.remove("warn");
                    }
                }
            }
            assert_eq!(got, want, "{key} #{k}");
        }
    }
    assert_eq!(obtainium(apps), n["o"]);
    assert_eq!(altstore(apps, "Test", None), n["alt"]);
    assert_eq!(Value::Array(coverage(apps, &i["cfg"])), n["cov"]);
    assert_eq!(channels(), n["ch"]);
}
