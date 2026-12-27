// SPDX-License-Identifier: Apache-2.0
//! Criptare cu parolă (scrypt 2^17,8,1 + AES-256-GCM), format identic cu varianta Node.
use crate::crypto::*;
use crate::util::*;
use serde_json::{Value, json};

pub fn seal(data: &[u8], pass: &str) -> R<String> {
    if pass.chars().count() < 12 {
        return err("Parola trebuie să aibă cel puțin 12 caractere.");
    }
    let (salt, iv) = (rand_bytes::<16>(), rand_bytes::<12>());
    let key = scrypt_key(pass, &salt, 17)?;
    let (ct, tag) = aes_seal(&key, &iv, data)?;
    Ok(serde_json::to_string(
        &json!({"v":1,"kdf":"scrypt-17-8-1","salt":b64(&salt),"iv":b64(&iv),"tag":b64(&tag),"ct":b64(&ct)}),
    )?)
}
pub fn unseal(json_text: &str, pass: &str) -> R<Vec<u8>> {
    let f: Value = serde_json::from_str(json_text)?;
    if f["v"] != 1 {
        return err("Format necunoscut.");
    }
    let bad = || Eroare("Parolă greșită sau fișier alterat.".into());
    let g = |k: &str| unb64(f[k].as_str().unwrap_or("")).map_err(|_| bad());
    let key = scrypt_key(pass, &g("salt")?, 17).map_err(|_| bad())?;
    aes_open(&key, &g("iv")?, &g("ct")?, &g("tag")?).ok_or_else(bad)
}
