// SPDX-License-Identifier: Apache-2.0
//! Seif local: conturile magazinelor, criptate cu parola principală. Format identic cu varianta Node.
use crate::crypto::*;
use crate::util::*;
use serde_json::{Value, json};
use std::path::PathBuf;
use std::time::{Duration, Instant};
use unicode_normalization::UnicodeNormalization;

fn derive(pass: &str, salt: &[u8]) -> R<[u8; 32]> {
    scrypt_key(&pass.nfkc().collect::<String>(), salt, 17)
}

pub fn base32_decode(s: &str) -> R<Vec<u8>> {
    const A: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZ234567";
    let (mut bits, mut out, mut n) = (0u32, Vec::new(), 0u32);
    for c in s
        .to_uppercase()
        .chars()
        .filter(|c| !c.is_whitespace() && *c != '=' && *c != '-')
    {
        let Some(i) = A.iter().position(|&x| x as char == c) else {
            return err("secret TOTP invalid (nu e base32)");
        };
        bits = (bits << 5) | i as u32;
        n += 5;
        if n >= 8 {
            n -= 8;
            out.push(((bits >> n) & 0xff) as u8);
            bits &= (1 << n) - 1;
        }
    }
    Ok(out)
}
/// RFC 6238: HMAC-SHA1, pas de 30 s, 6 cifre.
pub fn totp(secret: &str, at_ms: i64, digits: u32, step: i64) -> R<String> {
    use hmac::{Hmac, KeyInit, Mac};
    let key = base32_decode(secret)?;
    let mut m = <Hmac<sha1::Sha1> as KeyInit>::new_from_slice(&key)
        .map_err(|_| Eroare("cheie TOTP".into()))?;
    m.update(&((at_ms / 1000 / step) as u64).to_be_bytes());
    let h = m.finalize().into_bytes();
    let o = (h[h.len() - 1] & 15) as usize;
    let n = (((h[o] & 0x7f) as u32) << 24)
        | ((h[o + 1] as u32) << 16)
        | ((h[o + 2] as u32) << 8)
        | h[o + 3] as u32;
    Ok(format!(
        "{:0w$}",
        n % 10u32.pow(digits),
        w = digits as usize
    ))
}
pub fn totp_remaining(at_ms: i64, step: i64) -> i64 {
    step - (at_ms / 1000 % step)
}

pub fn generate_password(len: usize) -> String {
    let sets: [&[u8]; 4] = [
        b"abcdefghijkmnopqrstuvwxyz",
        b"ABCDEFGHJKLMNPQRSTUVWXYZ",
        b"23456789",
        b"!@#$%^&*-_=+?",
    ];
    let all: Vec<u8> = sets.concat();
    let mut out: Vec<u8> = sets.iter().map(|s| s[rand_below(s.len())]).collect();
    while out.len() < len {
        out.push(all[rand_below(all.len())]);
    }
    for i in (1..out.len()).rev() {
        out.swap(i, rand_below(i + 1));
    }
    String::from_utf8(out).unwrap()
}

pub struct Vault {
    pub path: PathBuf,
    idle: Duration,
    key: Option<[u8; 32]>,
    salt: Vec<u8>,
    data: Value,
    last: Instant,
}
impl Vault {
    pub fn new(path: PathBuf) -> Vault {
        Vault {
            path,
            idle: Duration::from_secs(600),
            key: None,
            salt: vec![],
            data: json!({"entries": []}),
            last: Instant::now(),
        }
    }
    pub fn with_idle(mut self, d: Duration) -> Vault {
        self.idle = d;
        self
    }
    pub fn exists(&self) -> bool {
        self.path.exists()
    }
    pub fn unlocked(&mut self) -> bool {
        self.expire();
        self.key.is_some()
    }
    pub fn expire(&mut self) {
        if self.key.is_some() && self.last.elapsed() > self.idle {
            self.lock();
        }
    }
    pub fn lock(&mut self) {
        self.key = None;
        self.data = json!({"entries": []});
    }
    fn need(&mut self) -> R<()> {
        self.expire();
        if self.key.is_none() {
            return err("Seiful este blocat.");
        }
        self.last = Instant::now();
        Ok(())
    }
    pub fn init(&mut self, pass: &str) -> R<()> {
        if self.exists() {
            return err("Seiful există deja.");
        }
        if pass.chars().count() < 12 {
            return err("Parola principală trebuie să aibă cel puțin 12 caractere.");
        }
        self.salt = rand_bytes::<16>().to_vec();
        self.key = Some(derive(pass, &self.salt)?);
        self.data = json!({"entries": []});
        self.last = Instant::now();
        self.save()
    }
    pub fn unlock(&mut self, pass: &str) -> R<()> {
        let f: Value = serde_json::from_str(&std::fs::read_to_string(&self.path)?)?;
        let g = |k: &str| {
            unb64(f[k].as_str().unwrap_or("")).map_err(|_| Eroare("Fișier de seif alterat.".into()))
        };
        let salt = g("salt")?;
        let key = derive(pass, &salt)?;
        let plain = aes_open(&key, &g("iv")?, &g("ct")?, &g("tag")?)
            .ok_or_else(|| Eroare("Parolă principală greșită.".into()))?;
        self.data = serde_json::from_slice(&plain)?;
        self.salt = salt;
        self.key = Some(key);
        self.last = Instant::now();
        Ok(())
    }
    fn save(&self) -> R<()> {
        let key = self
            .key
            .ok_or_else(|| Eroare("Seiful este blocat.".into()))?;
        self.save_with(&key, &self.salt)
    }
    fn save_with(&self, key: &[u8; 32], salt: &[u8]) -> R<()> {
        let iv = rand_bytes::<12>();
        let (ct, tag) = aes_seal(key, &iv, serde_json::to_string(&self.data)?.as_bytes())?;
        let out = json!({"v":1,"kdf":"scrypt","N":1u32<<17,"salt":b64(salt),"iv":b64(&iv),"tag":b64(&tag),"ct":b64(&ct)});
        write_atomic(&self.path, serde_json::to_string(&out)?.as_bytes(), true)
    }
    fn entries(&self) -> &Vec<Value> {
        self.data["entries"].as_array().unwrap()
    }
    fn find(&self, id: &str) -> Option<usize> {
        self.entries().iter().position(|e| e["id"] == id)
    }
    pub fn list(&mut self) -> R<Vec<Value>> {
        self.need()?;
        Ok(self
            .entries()
            .iter()
            .map(|e| {
                let mut r = e.clone();
                let o = r.as_object_mut().unwrap();
                let hp = o.remove("password").map(|v| v != "").unwrap_or(false);
                let ht = o.remove("totp").map(|v| v != "").unwrap_or(false);
                let hn = o.remove("notes").map(|v| v != "").unwrap_or(false);
                o.insert("hasPassword".into(), json!(hp));
                o.insert("hasTotp".into(), json!(ht));
                o.insert("hasNotes".into(), json!(hn));
                r
            })
            .collect())
    }
    pub fn get(&mut self, id: &str, field: &str) -> R<String> {
        self.need()?;
        let Some(i) = self.find(id) else {
            return err("Intrare inexistentă.");
        };
        if !["password", "username", "notes"].contains(&field) {
            return err("Câmp invalid.");
        }
        Ok(self.entries()[i][field].as_str().unwrap_or("").to_string())
    }
    pub fn code(&mut self, id: &str) -> R<(String, i64)> {
        self.need()?;
        let Some(i) = self.find(id) else {
            return err("Intrarea nu are secret TOTP.");
        };
        let s = self.entries()[i]["totp"].as_str().unwrap_or("").to_string();
        if s.is_empty() {
            return err("Intrarea nu are secret TOTP.");
        }
        let now = now_ms();
        Ok((totp(&s, now, 6, 30)?, totp_remaining(now, 30)))
    }
    pub fn put(&mut self, e: &Value) -> R<String> {
        self.need()?;
        let clip = |k: &str, n: usize| {
            e[k].as_str()
                .unwrap_or("")
                .chars()
                .take(n)
                .collect::<String>()
        };
        let given = |k: &str| {
            e[k].as_str()
                .filter(|s| !s.is_empty())
                .map(|s| s.to_string())
        };
        if let Some(t) = given("totp") {
            base32_decode(&t)?;
        }
        let id = given("id").unwrap_or_else(rand_hex::<8>);
        let cur = self.find(&id).map(|i| self.entries()[i].clone());
        let old = |k: &str| {
            cur.as_ref()
                .and_then(|c| c[k].as_str())
                .unwrap_or("")
                .to_string()
        };
        let next = json!({
            "id": id, "store": clip("store", 60), "name": clip("name", 120), "url": clip("url", 300), "username": clip("username", 200),
            "password": given("password").map(|p| p.chars().take(500).collect::<String>()).unwrap_or_else(|| old("password")),
            "totp": given("totp").map(|t| t.chars().filter(|c| !c.is_whitespace()).take(200).collect::<String>()).unwrap_or_else(|| old("totp")),
            "notes": if e.get("notes").is_some() { json!(clip("notes", 4000)) } else { json!(old("notes")) },
            "updated": iso_ms(now_ms()),
        });
        let arr = self.data["entries"].as_array_mut().unwrap();
        match arr.iter().position(|x| x["id"] == next["id"]) {
            Some(i) => arr[i] = next,
            None => arr.push(next),
        }
        self.save()?;
        Ok(id)
    }
    pub fn remove(&mut self, id: &str) -> R<()> {
        self.need()?;
        self.data["entries"]
            .as_array_mut()
            .unwrap()
            .retain(|x| x["id"] != id);
        self.save()
    }
    pub fn change_passphrase(&mut self, old_pass: &str, new_pass: &str) -> R<()> {
        self.need()?;
        if new_pass.chars().count() < 12 {
            return err("Parola nouă trebuie să aibă cel puțin 12 caractere.");
        }
        let mut probe = Vault::new(self.path.clone());
        probe
            .unlock(old_pass)
            .map_err(|_| Eroare("Parola veche este greșită.".into()))?;
        let salt = rand_bytes::<16>().to_vec();
        let key = derive(new_pass, &salt)?;
        self.save_with(&key, &salt)?;
        self.salt = salt;
        self.key = Some(key);
        Ok(())
    }
}
