// SPDX-License-Identifier: Apache-2.0
//! Semnare și verificare (SHA256SUMS + SHA256SUMS.sig + PECETE.json), registrul de chei pe aplicație.
use crate::crypto::*;
use crate::util::*;
use serde_json::{Value, json};
use std::path::{Path, PathBuf};

pub const RESERVED: [&str; 3] = ["SHA256SUMS", "SHA256SUMS.sig", "PECETE.json"];

pub struct Signed {
    pub key_id: String,
    pub count: usize,
}

pub fn keygen(out: &Path) -> R<(String, PathBuf, PathBuf)> {
    std::fs::create_dir_all(out)?;
    let priv_p = out.join("pecete.key");
    if priv_p.exists() {
        return err(format!(
            "{} există deja; nu îl suprascriu.",
            priv_p.display()
        ));
    }
    let k = generate_key();
    write_atomic(&priv_p, priv_pem(&k)?.as_bytes(), true)?;
    let pub_p = out.join("pecete.pub");
    std::fs::write(&pub_p, pub_pem(&k.verifying_key())?)?;
    Ok((key_id(&k.verifying_key())?, priv_p, pub_p))
}

pub fn sign_files(key: &ed25519_dalek::SigningKey, files: &[PathBuf], out: &Path) -> R<Signed> {
    let mut entries: Vec<(String, String)> = Vec::new();
    for f in files {
        let name = f
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("")
            .to_string();
        if RESERVED.contains(&name.as_str()) {
            continue;
        }
        if entries.iter().any(|(n, _)| *n == name) {
            return err(format!("nume duplicat în lot: {name}"));
        }
        let data =
            std::fs::read(f).map_err(|e| Eroare(format!("nu pot citi {}: {e}", f.display())))?;
        entries.push((name, sha256_hex(&data)));
    }
    if entries.is_empty() {
        return err("niciun fișier de semnat.");
    }
    entries.sort_by(|a, b| a.0.cmp(&b.0));
    std::fs::create_dir_all(out)?;
    let sums: String = entries.iter().map(|(n, h)| format!("{h}  {n}\n")).collect();
    let sig = sign(key, sums.as_bytes());
    std::fs::write(out.join("SHA256SUMS"), &sums)?;
    std::fs::write(out.join("SHA256SUMS.sig"), format!("{sig}\n"))?;
    let kid = key_id(&key.verifying_key())?;
    let env = |k: &str| std::env::var(k).map(Value::String).unwrap_or(Value::Null);
    let manifest = json!({
        "tool": "PECETE", "algorithm": "Ed25519 over SHA256SUMS", "keyId": kid,
        "createdAt": iso_ms(now_ms()),
        "repository": env("GITHUB_REPOSITORY"), "commit": env("GITHUB_SHA"), "workflowRun": env("GITHUB_RUN_ID"),
        "files": entries.iter().map(|(n, h)| json!({"name": n, "sha256": h})).collect::<Vec<_>>(),
    });
    std::fs::write(
        out.join("PECETE.json"),
        serde_json::to_string_pretty(&manifest)? + "\n",
    )?;
    Ok(Signed {
        key_id: kid,
        count: entries.len(),
    })
}

pub struct Line {
    pub name: String,
    pub status: &'static str,
}
pub struct Verified {
    pub key_id: String,
    pub lines: Vec<Line>,
    pub bad: usize,
}

pub fn verify_dir(pubkey_pem: &str, dir: &Path) -> R<Verified> {
    let pubk = load_pub(pubkey_pem)?;
    let (sp, gp) = (dir.join("SHA256SUMS"), dir.join("SHA256SUMS.sig"));
    if !sp.exists() || !gp.exists() {
        return err("lipsesc SHA256SUMS sau SHA256SUMS.sig.");
    }
    let sums = std::fs::read(&sp)?;
    let sig = std::fs::read_to_string(&gp)?;
    if !verify(&pubk, &sums, sig.trim()) {
        return err("SEMNĂTURĂ INVALIDĂ (cheia nu corespunde sau lista a fost modificată).");
    }
    let text = String::from_utf8_lossy(&sums).to_string();
    let mut lines = Vec::new();
    let mut bad = 0;
    for l in text.trim().split('\n') {
        let ok_fmt = l.len() > 66
            && l.as_bytes()[64..66] == *b"  "
            && l[..64]
                .bytes()
                .all(|c| c.is_ascii_digit() || (b'a'..=b'f').contains(&c));
        if !ok_fmt {
            return err(format!("linie invalidă în SHA256SUMS: {l}"));
        }
        let (h, name) = (&l[..64], &l[66..]);
        if name.contains('/') || name.contains('\\') || name == ".." {
            return err(format!("nume nepermis în SHA256SUMS: {name}"));
        }
        let p = dir.join(name);
        if !p.exists() {
            lines.push(Line {
                name: name.into(),
                status: "LIPSĂ     ",
            });
            bad += 1;
            continue;
        }
        let ok = sha256_hex(&std::fs::read(&p)?) == h;
        if !ok {
            bad += 1;
        }
        lines.push(Line {
            name: name.into(),
            status: if ok { "OK       " } else { "MODIFICAT" },
        });
    }
    Ok(Verified {
        key_id: key_id(&pubk)?,
        lines,
        bad,
    })
}

/// Cheia privată: fișier sau variabila PECETE_KEY.
pub fn load_private(file: Option<&str>) -> R<ed25519_dalek::SigningKey> {
    let pem = match file {
        Some(f) => {
            std::fs::read_to_string(f).map_err(|e| Eroare(format!("nu pot citi cheia {f}: {e}")))?
        }
        None => std::env::var("PECETE_KEY").map_err(|_| {
            Eroare("lipsește cheia: folosește --key FISIER sau variabila PECETE_KEY.".into())
        })?,
    };
    load_priv(&pem)
}

// ---------- registrul de chei pe aplicație ----------
pub struct Registry {
    pub path: PathBuf,
    pub d: Value,
}
impl Registry {
    pub fn open(path: &Path) -> Registry {
        let d = std::fs::read_to_string(path)
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .unwrap_or_else(|| json!({"repos": {}}));
        Registry {
            path: path.into(),
            d,
        }
    }
    fn save(&self) -> R<()> {
        write_atomic(
            &self.path,
            serde_json::to_string_pretty(&self.d)?.as_bytes(),
            true,
        )
    }
    pub fn get(&self, repo: &str) -> Option<&Value> {
        self.d["repos"].get(repo.to_lowercase())
    }
    pub fn ensure(
        &mut self,
        master: &ed25519_dalek::SigningKey,
        repo: &str,
    ) -> R<(ed25519_dalek::SigningKey, String)> {
        let k = repo.to_lowercase();
        let cur = self.d["repos"]
            .get(&k)
            .cloned()
            .unwrap_or(json!({"epoch": 1, "revoked": []}));
        let epoch = cur["epoch"].as_u64().unwrap_or(1) as u32;
        let dk = derive_repo_key(master, repo, epoch)?;
        let pubp = pub_pem(&dk.verifying_key())?;
        let mut e = cur.clone();
        e["keyId"] = json!(key_id(&dk.verifying_key())?);
        e["pub"] = json!(pubp);
        if e.get("createdAt").is_none() {
            e["createdAt"] = json!(iso_ms(now_ms()));
        }
        self.d["repos"][&k] = e;
        self.save()?;
        Ok((dk, pubp))
    }
    pub fn rotate(
        &mut self,
        master: &ed25519_dalek::SigningKey,
        repo: &str,
        reason: &str,
    ) -> R<(ed25519_dalek::SigningKey, String)> {
        let k = repo.to_lowercase();
        let Some(cur) = self.d["repos"].get_mut(&k) else {
            return err("Depozit fără cheie.");
        };
        let old = json!({"keyId": cur["keyId"], "epoch": cur["epoch"], "at": iso_ms(now_ms()), "reason": reason});
        if !cur["revoked"].is_array() {
            cur["revoked"] = json!([]);
        }
        cur["revoked"].as_array_mut().unwrap().push(old);
        let epoch = cur["epoch"].as_u64().unwrap_or(1) as u32 + 1;
        cur["epoch"] = json!(epoch);
        let dk = derive_repo_key(master, repo, epoch)?;
        let pubp = pub_pem(&dk.verifying_key())?;
        cur["keyId"] = json!(key_id(&dk.verifying_key())?);
        cur["pub"] = json!(pubp);
        cur["createdAt"] = json!(iso_ms(now_ms()));
        self.save()?;
        Ok((dk, pubp))
    }
    pub fn revoked_list(&self) -> Vec<Value> {
        let mut v = Vec::new();
        if let Some(m) = self.d["repos"].as_object() {
            for (repo, e) in m {
                if let Some(a) = e["revoked"].as_array() {
                    for r in a {
                        let mut r = r.clone();
                        r["repo"] = json!(repo);
                        v.push(r);
                    }
                }
            }
        }
        v
    }
}
