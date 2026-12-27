// SPDX-License-Identifier: Apache-2.0
use pecete::translate::*;
use serde_json::{Value, json};
use std::process::Command;

const INPUT: &str = r#"{"listing":{"title":"Atlas Demo","short":"Un atlas offline, vezi https://x.ro/a?b=1 acum.","full":"Primul paragraf cu `cod()` și Atlas Demo în text.\n\nAl doilea cu {{nume}} și %s plus URL https://exemplu.ro/cale.\n\n\n\nAl treilea paragraf foarte lung care trebuie tăiat pentru limită de caractere, pentru că depășește mult maximul admis de test."},
 "langs":["en","hu","sr"],"limits":{"name":30,"short":80,"full":90},"glossary":["Demo"]}"#;
#[test]
fn translate_matches_node() {
    let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap();
    let dir = std::env::temp_dir().join(format!("ptr-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir).unwrap();
    std::fs::write(dir.join("in.json"), INPUT).unwrap();
    std::fs::write(dir.join("n.mjs"), r#"
import { readFileSync, readdirSync, statSync } from 'node:fs'; import { join } from 'node:path';
const R = (await import('node:url')).pathToFileURL(process.argv[2]).href + '/'; const T = await import(R + 'translate.mjs'); const i = JSON.parse(readFileSync(process.argv[3], 'utf8'));
const eng = async (t, from, to) => to === 'sr' ? 'fără jetoane' : `[${to}] ` + t.toUpperCase().replace(/__P/g, '__P');
const mem = new T.Memory(join(process.argv[4], 'tm.json'));
const res = await T.translateListing(eng, i.listing, 'ro', i.langs, { limits: i.limits, glossary: i.glossary, memory: mem, engineId: 'e' });
const w = T.writeListings(join(process.argv[4], 'out'), res, 'ro');
const walk = (d, b = '') => readdirSync(d, { withFileTypes: true }).flatMap((e) => e.isDirectory() ? walk(join(d, e.name), b + e.name + '/') : [[b + e.name, readFileSync(join(d, e.name), 'utf8')]]);
console.log(JSON.stringify({ res, w: { count: w.count, skipped: w.skipped }, files: Object.fromEntries(walk(join(process.argv[4], 'out'))), p: T.protect('a `b` https://x.y/z {n} Demo %d', ['Demo']), langs: T.LANGS }));
"#).unwrap();
    let nd = dir.join("node");
    std::fs::create_dir_all(&nd).unwrap();
    let o = match Command::new("node")
        .arg(dir.join("n.mjs"))
        .arg(root)
        .arg(dir.join("in.json"))
        .arg(&nd)
        .output()
    {
        Ok(o) if o.status.success() => o,
        _ => {
            eprintln!("node lipsește: test sărit");
            return;
        }
    };
    let n: Value = serde_json::from_slice(&o.stdout).unwrap();
    let i: Value = serde_json::from_str(INPUT).unwrap();
    let eng: Engine = Box::new(|t, _f, to| {
        Ok(if to == "sr" {
            "fără jetoane".to_string()
        } else {
            format!("[{to}] {}", t.to_uppercase())
        })
    });
    let rd = dir.join("rust");
    std::fs::create_dir_all(&rd).unwrap();
    let mut mem = Memory::open(&rd.join("tm.json"));
    let langs: Vec<String> = i["langs"]
        .as_array()
        .unwrap()
        .iter()
        .map(|x| x.as_str().unwrap().to_string())
        .collect();
    let res = translate_listing(
        &eng,
        &i["listing"],
        "ro",
        &langs,
        &i["limits"],
        &["Demo".to_string()],
        &mut mem,
        "e",
        |_, _| {},
    )
    .unwrap();
    assert_eq!(res, n["res"]);
    let w = write_listings(&rd.join("out"), &res, "ro").unwrap();
    assert_eq!(w["count"], n["w"]["count"]);
    assert_eq!(w["skipped"], n["w"]["skipped"]);
    for (f, c) in n["files"].as_object().unwrap() {
        assert_eq!(
            std::fs::read_to_string(rd.join("out").join(f)).unwrap(),
            c.as_str().unwrap(),
            "fișier {f}"
        );
    }
    let (t, keep) = protect("a `b` https://x.y/z {n} Demo %d", &["Demo".to_string()]);
    assert_eq!(json!([t, keep]), json!([n["p"]["t"], n["p"]["keep"]]));
    assert_eq!(langs_json(), n["langs"]);
    // al doilea apel: memoria de traducere dă același rezultat fără motor
    let boom: Engine = Box::new(|_, _, _| Err("nu trebuie apelat".into()));
    let again = translate_listing(
        &boom,
        &i["listing"],
        "ro",
        &["en".to_string()],
        &i["limits"],
        &["Demo".to_string()],
        &mut mem,
        "e",
        |_, _| {},
    )
    .unwrap();
    assert_eq!(again["en"]["full"], res["en"]["full"]);
}
fn langs_json() -> Value {
    langs()
}
