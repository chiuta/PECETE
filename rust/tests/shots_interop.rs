// SPDX-License-Identifier: Apache-2.0
use pecete::shots::*;
use serde_json::{Value, json};
use std::process::Command;
#[test]
fn shots_match_node_and_render() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap();
    let t = std::env::temp_dir().join(format!("psh-{}", std::process::id()));
    std::fs::create_dir_all(&t).unwrap();
    std::fs::write(t.join("n.mjs"), r#"import { createRequire } from 'node:module'; const require = createRequire(import.meta.url); const S = await import(require('node:url').pathToFileURL(require('node:path').join(process.argv[2], 'shots.mjs')).href); console.log(JSON.stringify({ a: S.composeHtml({ w: 1080, h: 1920, image: 'data:x', caption: 'Titlu <b>' }), b: S.composeHtml({ w: 1024, h: 500, image: 'data:y', caption: '', banner: true, bg: ['#111', '#222'] }), p: S.PRESETS }));"#).unwrap();
    if let Ok(o) = Command::new("node").arg(t.join("n.mjs")).arg(root).output() {
        if o.status.success() {
            let n: Value = serde_json::from_slice(&o.stdout).unwrap();
            assert_eq!(
                compose_html(1080, 1920, "data:x", "Titlu <b>", None, false),
                n["a"].as_str().unwrap()
            );
            assert_eq!(
                compose_html(1024, 500, "data:y", "", Some(("#111", "#222")), true),
                n["b"].as_str().unwrap()
            );
            assert_eq!(presets(), n["p"]);
        }
    }
    // randare reală, dacă există Chrome
    if find_browser().is_none() {
        eprintln!("fără browser: randarea e sărită");
        return;
    }
    let page = t.join("app.html");
    std::fs::write(&page, "<!doctype html><title>t</title><body style='background:#c33;color:#fff;font:60px sans-serif'>Salut").unwrap();
    let made = capture_app(&page, &t.join("out"), &["msstore".to_string()], "Demo", 800)
        .expect("capturile");
    assert_eq!(made.len(), 2);
    for m in &made {
        let f = std::path::PathBuf::from(m["file"].as_str().unwrap());
        let b = std::fs::read(&f).unwrap();
        assert_eq!(&b[1..4], b"PNG");
        let (w, h) = (
            u32::from_be_bytes(b[16..20].try_into().unwrap()),
            u32::from_be_bytes(b[20..24].try_into().unwrap()),
        );
        assert_eq!((json!(w), json!(h)), (m["w"].clone(), m["h"].clone()));
    }
    let (ic, generic) = make_icons(None, &t.join("ic"), &["play".to_string()]).unwrap();
    assert!(generic && ic.len() == 1);
    let _ = std::fs::remove_dir_all(&t);
}
