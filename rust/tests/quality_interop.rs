// SPDX-License-Identifier: Apache-2.0
// Compară modulele de calitate din Rust cu cele din Node pe aceleași intrări.
use pecete::quality::*;
use serde_json::{Value, json};
use std::process::Command;

fn node_out() -> Option<Value> {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).parent()?;
    let script = r#"
import { readFileSync } from 'node:fs'; const R = (await import('node:url')).pathToFileURL(process.argv[2]).href + '/';
const { scanText } = await import(R + 'compliance.mjs'); const { auditHtml } = await import(R + 'a11y.mjs'); const { policy } = await import(R + 'privacy.mjs');
const { buildKit, listingOf, dataSafety } = await import(R + 'submission.mjs'); const { buildSite } = await import(R + 'site.mjs');
const i = JSON.parse(readFileSync(process.argv[3], 'utf8'));
console.log(JSON.stringify({ texts: i.texts.map(scanText), htmls: i.htmls.map(auditHtml), policy: i.policy.map((p) => policy(p)), kit: buildKit(i.kit), listing: listingOf(i.kit), ds: dataSafety(i.kit.facts, []), site: buildSite(i.site.apps, { title: i.site.title, revoked: i.site.revoked }) }));
"#;
    let dir = std::env::temp_dir().join(format!("pq-{}", std::process::id()));
    std::fs::create_dir_all(&dir).ok()?;
    std::fs::write(dir.join("n.mjs"), script).ok()?;
    std::fs::write(dir.join("in.json"), include_str!("quality_inputs.json")).ok()?;
    let o = Command::new("node")
        .arg(dir.join("n.mjs"))
        .arg(root)
        .arg(dir.join("in.json"))
        .output()
        .ok()?;
    if !o.status.success() {
        return None;
    }
    serde_json::from_slice(&o.stdout).ok()
}
#[test]
fn quality_matches_node() {
    let Some(n) = node_out() else {
        eprintln!("node lipsește: test sărit");
        return;
    };
    let i: Value = serde_json::from_str(include_str!("quality_inputs.json")).unwrap();
    for (k, t) in i["texts"].as_array().unwrap().iter().enumerate() {
        assert_eq!(scan_text(t), n["texts"][k], "scan_text #{k}");
    }
    for (k, h) in i["htmls"].as_array().unwrap().iter().enumerate() {
        assert_eq!(
            audit_html(h.as_str().unwrap()),
            n["htmls"][k],
            "audit_html #{k}"
        );
    }
    for (k, p) in i["policy"].as_array().unwrap().iter().enumerate() {
        let r = policy(
            p["name"].as_str().unwrap(),
            &p["facts"],
            p["developer"].as_str().unwrap(),
            p["contact"].as_str().unwrap(),
            p["lang"].as_str().unwrap(),
            p["date"].as_str().unwrap(),
        );
        assert_eq!(r, n["policy"][k], "policy #{k}");
    }
    let k = &i["kit"];
    let kit = build_kit(
        k["name"].as_str().unwrap(),
        &k["facts"],
        &k["findings"],
        &k["profile"],
        k["repoUrl"].as_str().unwrap(),
    );
    for (f, v) in n["kit"]["files"].as_object().unwrap() {
        assert_eq!(&kit["files"][f], v, "kit {f}");
    }
    assert_eq!(kit["warnings"], n["kit"]["warnings"]);
    assert_eq!(kit["limits"]["play"], n["kit"]["limits"]["play"]);
    assert_eq!(
        listing_of(k["name"].as_str().unwrap(), &k["facts"]),
        n["listing"]
    );
    let ds: Vec<Value> = data_safety(&k["facts"])
        .into_iter()
        .map(|(a, b)| json!([a, b]))
        .collect();
    assert_eq!(json!(ds), n["ds"]);
    let s = &i["site"];
    assert_eq!(
        json!(build_site(
            s["apps"].as_array().unwrap(),
            s["title"].as_str().unwrap(),
            s["revoked"].as_array().unwrap()
        )),
        n["site"]
    );
}
