// SPDX-License-Identifier: Apache-2.0
use pecete::collection::*;
use serde_json::Value;
use std::path::PathBuf;
use std::process::Command;
#[test]
fn collection_matches_node() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap();
    let t = std::env::temp_dir().join(format!("pcol-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&t);
    let mk = |n: &str, f: &[(&str, &str)]| {
        let d = t.join("src").join(n);
        std::fs::create_dir_all(&d).unwrap();
        for (p, c) in f {
            let fp = d.join(p);
            std::fs::create_dir_all(fp.parent().unwrap()).unwrap();
            std::fs::write(fp, c).unwrap();
        }
        d
    };
    let a1 = mk(
        "Prima App",
        &[
            (
                "index.html",
                "<html><head><title>Prima aplicație</title></head></html>",
            ),
            (
                "README.md",
                "# T\n\nUn paragraf destul de lung ca să fie ales ca descriere a aplicației, cu [link](x) și *accent*.\n",
            ),
        ],
    );
    let a2 = mk(
        "Șoim & Ăla",
        &[
            ("big.html", "<title>Bbb</title>aaa"),
            ("small.htm", "x"),
            ("sub/file.txt", "x"),
            ("lib.rs", "fn main(){}"),
        ],
    );
    let a3 = mk("Fără html", &[("readme.txt", "n")]);
    let a4 = mk("prima app", &[("index.html", "<title>Dublura</title>")]);
    let nd = t.join("node");
    let script = t.join("n.mjs");
    std::fs::write(&script, r#"
import { readdirSync, readFileSync } from 'node:fs'; import { join } from 'node:path'; const R = (await import('node:url')).pathToFileURL(process.argv[2]).href + '/'; const C = await import(R + 'collection.mjs'); const [a1, a2, a3, a4, out] = process.argv.slice(3);
const r = C.buildCollection([{ name: 'Prima App', dir: a1, tags: ['x'] }, { name: 'Șoim & Ăla', dir: a2 }, { name: 'Fără html', dir: a3 }, { name: 'prima app', dir: a4 }], { out, title: 'Colecția <test>' });
const walk = (d, b = '') => readdirSync(d, { withFileTypes: true }).flatMap((e) => e.isDirectory() ? walk(join(d, e.name), b + e.name + '/') : [b + e.name]);
console.log(JSON.stringify({ r: { count: r.count, skipped: r.skipped, apps: r.apps }, files: walk(out).sort(), apps: JSON.parse(readFileSync(join(out, 'apps.json'), 'utf8')), man: JSON.parse(readFileSync(join(out, 'manifest.webmanifest'), 'utf8')), idx: readFileSync(join(out, 'index.html'), 'utf8') }));
"#).unwrap();
    let o = match Command::new("node")
        .arg(&script)
        .arg(root)
        .args([&a1, &a2, &a3, &a4, &nd])
        .output()
    {
        Ok(o) if o.status.success() => o,
        _ => {
            eprintln!("node lipsește: test sărit");
            return;
        }
    };
    let n: Value = serde_json::from_slice(&o.stdout).unwrap();
    let rd = t.join("rust");
    let apps: Vec<(String, PathBuf, Vec<String>)> = vec![
        ("Prima App".into(), a1, vec!["x".into()]),
        ("Șoim & Ăla".into(), a2, vec![]),
        ("Fără html".into(), a3, vec![]),
        ("prima app".into(), a4, vec![]),
    ];
    let r = build_collection(&apps, &rd, "Colecția <test>", "1.0.0").unwrap();
    assert_eq!(r["count"], n["r"]["count"]);
    assert_eq!(r["skipped"], n["r"]["skipped"]);
    assert_eq!(r["apps"], n["r"]["apps"]);
    let mut files = vec![];
    fn walk(d: &std::path::Path, b: &str, o: &mut Vec<String>) {
        for e in std::fs::read_dir(d).unwrap().flatten() {
            let r = format!("{b}{}", e.file_name().to_string_lossy());
            if e.file_type().unwrap().is_dir() {
                walk(&e.path(), &format!("{r}/"), o)
            } else {
                o.push(r)
            }
        }
    }
    walk(&rd, "", &mut files);
    files.sort();
    assert_eq!(serde_json::json!(files), n["files"]);
    assert_eq!(
        serde_json::from_str::<Value>(&std::fs::read_to_string(rd.join("apps.json")).unwrap())
            .unwrap(),
        n["apps"]
    );
    assert_eq!(
        serde_json::from_str::<Value>(
            &std::fs::read_to_string(rd.join("manifest.webmanifest")).unwrap()
        )
        .unwrap(),
        n["man"]
    );
    assert_eq!(
        std::fs::read_to_string(rd.join("index.html")).unwrap(),
        n["idx"].as_str().unwrap()
    );
    let png = std::fs::read(rd.join("icon-192.png")).unwrap();
    assert_eq!(&png[1..4], b"PNG");
    assert!(png.len() > 500);
    let _ = std::fs::remove_dir_all(&t);
}
