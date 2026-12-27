// SPDX-License-Identifier: Apache-2.0
//! Compatibilitate cu varianta Node: fișierele create de una se citesc în cealaltă.
//! Testele se omit (cu mesaj) dacă `node` nu e disponibil.
use pecete::{core, crypto, seal, util, vault};
use std::path::PathBuf;
use std::process::Command;

fn root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .parent()
        .unwrap()
        .to_path_buf()
}
fn node(code: &str) -> Option<String> {
    let o = Command::new("node")
        .current_dir(root())
        .args(["--input-type=module", "-e", code])
        .output()
        .ok()?;
    if !o.status.success() {
        panic!("node a eșuat: {}", String::from_utf8_lossy(&o.stderr));
    }
    Some(String::from_utf8_lossy(&o.stdout).trim().to_string())
}
fn tmp(n: &str) -> PathBuf {
    let p = std::env::temp_dir().join(format!("pecete-rs-{n}-{}", util::rand_hex::<4>()));
    std::fs::create_dir_all(&p).unwrap();
    p
}

#[test]
fn seal_node_to_rust_and_back() {
    let Some(s) = node(
        "import {seal} from './seal.mjs'; console.log(seal(Buffer.from('taina din Node'),'parola-foarte-lunga'))",
    ) else {
        eprintln!("omis: fără node");
        return;
    };
    assert_eq!(
        seal::unseal(&s, "parola-foarte-lunga").unwrap(),
        b"taina din Node"
    );
    assert!(seal::unseal(&s, "alta-parola-lunga-1").is_err());
    let r = seal::seal("taina din Rust".as_bytes(), "parola-foarte-lunga").unwrap();
    let back = node(&format!("import {{unseal}} from './seal.mjs'; console.log(unseal({}, 'parola-foarte-lunga').toString())", serde_json::to_string(&r).unwrap())).unwrap();
    assert_eq!(back, "taina din Rust");
    assert!(seal::seal(b"x", "scurta").is_err());
}

#[test]
fn hkdf_keys_match_node() {
    let m = crypto::generate_key();
    let pem = crypto::priv_pem(&m).unwrap();
    for (repo, ep) in [("chiuta/A", 1u32), ("Chiuta/Ăă", 3)] {
        let r = crypto::key_id(
            &crypto::derive_repo_key(&m, repo, ep)
                .unwrap()
                .verifying_key(),
        )
        .unwrap();
        let n = node(&format!("import {{deriveRepoKey}} from './keys.mjs'; console.log(deriveRepoKey({}, {}, {}).keyId)",
            serde_json::to_string(&pem).unwrap(), serde_json::to_string(repo).unwrap(), ep)).unwrap();
        assert_eq!(r, n, "keyId diferit pentru {repo}");
    }
}

#[test]
fn vault_node_to_rust_and_back() {
    let d = tmp("vault");
    let p = d.join("vault.json");
    node(&format!("import {{Vault}} from './vault.mjs'; const v=new Vault({}); v.init('parola principala 123'); v.put({{store:'play',name:'Cont ăâ',url:'https://x',username:'u@x',password:'p!ss',totp:'JBSWY3DPEHPK3PXP',notes:'n'}}); v.lock()", serde_json::to_string(p.to_str().unwrap()).unwrap())).map(|_| ());
    if !p.exists() {
        eprintln!("omis: fără node");
        return;
    }
    let mut v = vault::Vault::new(p.clone());
    assert!(v.unlock("parola gresita 1234").is_err());
    v.unlock("parola principala 123").unwrap();
    let l = v.list().unwrap();
    assert_eq!(l.len(), 1);
    assert_eq!(l[0]["hasPassword"], true);
    assert!(l[0].get("password").is_none());
    let id = l[0]["id"].as_str().unwrap().to_string();
    assert_eq!(v.get(&id, "password").unwrap(), "p!ss");
    v.put(&serde_json::json!({"id": id, "name": "Redenumit", "store": "play"}))
        .unwrap(); // parola rămâne
    assert_eq!(v.get(&id, "password").unwrap(), "p!ss");
    v.lock();
    assert!(v.list().is_err());
    // Node citește ce a scris Rust
    let out = node(&format!("import {{Vault}} from './vault.mjs'; const v=new Vault({}); v.unlock('parola principala 123'); const e=v.data.entries[0]; console.log(e.name+'|'+e.password+'|'+e.totp)", serde_json::to_string(p.to_str().unwrap()).unwrap())).unwrap();
    assert_eq!(out, "Redenumit|p!ss|JBSWY3DPEHPK3PXP");
}

#[test]
fn totp_matches_rfc6238_and_node() {
    // RFC 6238, anexa B (SHA-1, secret „12345678901234567890”), t = 59 s → 94287082 pe 8 cifre
    let secret = "GEZDGNBVGY3TQOJQGEZDGNBVGY3TQOJQ";
    assert_eq!(vault::totp(secret, 59_000, 8, 30).unwrap(), "94287082");
    assert_eq!(
        vault::totp(secret, 1111111109_000, 8, 30).unwrap(),
        "07081804"
    );
    if let Some(n) = node(
        "import {totp} from './vault.mjs'; console.log(totp('JBSWY3DPEHPK3PXP', 1700000000000))",
    ) {
        assert_eq!(
            vault::totp("JBSWY3DPEHPK3PXP", 1_700_000_000_000, 6, 30).unwrap(),
            n
        );
    }
    assert_eq!(vault::generate_password(24).len(), 24);
}

#[test]
fn signing_roundtrip_and_tamper() {
    let d = tmp("sign");
    let k = crypto::generate_key();
    std::fs::write(d.join("a.txt"), "a").unwrap();
    std::fs::write(d.join("b.txt"), "b").unwrap();
    let out = d.join("out");
    core::sign_files(&k, &[d.join("b.txt"), d.join("a.txt")], &out).unwrap();
    let sums = std::fs::read_to_string(out.join("SHA256SUMS")).unwrap();
    assert!(sums.find("a.txt").unwrap() < sums.find("b.txt").unwrap() && sums.ends_with('\n'));
    for n in ["a.txt", "b.txt"] {
        std::fs::copy(d.join(n), out.join(n)).unwrap();
    }
    let pubp = crypto::pub_pem(&k.verifying_key()).unwrap();
    assert_eq!(core::verify_dir(&pubp, &out).unwrap().bad, 0);
    std::fs::write(out.join("a.txt"), "alterat").unwrap();
    assert_eq!(core::verify_dir(&pubp, &out).unwrap().bad, 1);
    let alta = crypto::pub_pem(&crypto::generate_key().verifying_key()).unwrap();
    assert!(core::verify_dir(&alta, &out).is_err());
    // fără nume duplicat
    std::fs::create_dir_all(d.join("s")).unwrap();
    std::fs::write(d.join("s/a.txt"), "x").unwrap();
    assert!(core::sign_files(&k, &[d.join("a.txt"), d.join("s/a.txt")], &out).is_err());
}
