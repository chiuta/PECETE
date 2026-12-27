// SPDX-License-Identifier: Apache-2.0
use pecete::{core, util, verifier};
use std::path::PathBuf;
use std::process::Command;

fn tmp(n: &str) -> PathBuf {
    let p = std::env::temp_dir().join(format!("pecete-ver-{n}-{}", util::rand_hex::<4>()));
    std::fs::create_dir_all(&p).unwrap();
    p
}

#[test]
fn page_has_no_network() {
    let h = verifier::verifier_html();
    for bad in [
        "fetch",
        "XMLHttpRequest",
        "http://",
        "https://",
        "WebSocket",
        "sendBeacon",
        "src=\"",
        "<link",
        "importScripts",
    ] {
        assert!(!h.contains(bad), "conține {bad}");
    }
    assert!(h.contains("default-src 'none'"));
    assert!(h.contains("script-src 'unsafe-inline'"));
    assert!(h.contains("SmartScreen") && h.contains("MODIFICAT") && h.contains("LIPSA"));
}

#[test]
fn page_verifies_in_node() {
    if Command::new("node").arg("--version").output().is_err() {
        eprintln!("omis: fără node");
        return;
    }
    let h = verifier::verifier_html();
    let s = h.find("<script>").unwrap() + 8;
    let e = h.rfind("</script>").unwrap();
    let work = tmp("w");
    let script = work.join("page.js");
    std::fs::write(&script, &h[s..e]).unwrap();
    // fixtures: două chei, fișiere semnate cu `core::sign_files` (ca `pecete sign`)
    let k1 = tmp("k1");
    let k2 = tmp("k2");
    core::keygen(&k1).unwrap();
    core::keygen(&k2).unwrap();
    let files = tmp("f");
    std::fs::write(files.join("a.exe"), b"binar A").unwrap();
    std::fs::write(files.join("b.zip"), b"arhiva B").unwrap();
    let key = core::load_private(Some(k1.join("pecete.key").to_str().unwrap())).unwrap();
    let out = tmp("o");
    core::sign_files(&key, &[files.join("a.exe"), files.join("b.zip")], &out).unwrap();
    let cfg = serde_json::json!({
        "script": script, "sums": std::fs::read_to_string(out.join("SHA256SUMS")).unwrap(),
        "sig": std::fs::read_to_string(out.join("SHA256SUMS.sig")).unwrap().trim(),
        "pub": std::fs::read_to_string(k1.join("pecete.pub")).unwrap(),
        "pub2": std::fs::read_to_string(k2.join("pecete.pub")).unwrap(),
    });
    let cfgp = work.join("cfg.json");
    std::fs::write(&cfgp, cfg.to_string()).unwrap();
    let driver = r#"
const fs=require('fs');const c=JSON.parse(fs.readFileSync(process.argv[2],'utf8'));
globalThis.__PECETE_TEST__={};
(0,eval)(fs.readFileSync(c.script,'utf8'));
const run=globalThis.__PECETE_TEST__.runAll;
const F=(n,s)=>({name:n,arrayBuffer:async()=>new TextEncoder().encode(s).buffer});
(async()=>{
 const st=r=>r.rows.map(x=>x.status+':'+x.name).join(',');
 let r=await run(c.sums,c.sig,c.pub,[F('a.exe','binar A'),F('b.zip','arhiva B')]);
 console.log('POS',r.sigOk,st(r));
 r=await run(c.sums,c.sig,c.pub,[F('a.exe','binar A'),F('b.zip','arhiva B!')]);
 console.log('TAMPER',r.sigOk,st(r));
 r=await run(c.sums,c.sig,c.pub,[F('a.exe','binar A')]);
 console.log('MISSING',r.sigOk,st(r));
 r=await run(c.sums,c.sig,c.pub2,[F('a.exe','binar A'),F('b.zip','arhiva B')]);
 console.log('WRONGKEY',r.sigOk);
 r=await run(c.sums+'\n',c.sig,c.pub,[]);
 console.log('SUMSEDIT',r.sigOk);
})().catch(e=>{console.error(e);process.exit(1)});
"#;
    let dp = work.join("driver.js");
    std::fs::write(&dp, driver).unwrap();
    let o = Command::new("node").arg(&dp).arg(&cfgp).output().unwrap();
    let so = String::from_utf8_lossy(&o.stdout).to_string();
    assert!(
        o.status.success(),
        "node: {}",
        String::from_utf8_lossy(&o.stderr)
    );
    assert!(so.contains("POS true OK:a.exe,OK:b.zip"), "{so}");
    assert!(so.contains("TAMPER true OK:a.exe,MODIFICAT:b.zip"), "{so}");
    assert!(so.contains("MISSING true OK:a.exe,LIPSA:b.zip"), "{so}");
    assert!(so.contains("WRONGKEY false"), "{so}");
    assert!(so.contains("SUMSEDIT false"), "{so}");
}
