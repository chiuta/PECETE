// SPDX-License-Identifier: Apache-2.0
//! Primitive criptografice, compatibile bit cu bit cu varianta Node: Ed25519 (PKCS#8/SPKI PEM),
//! SHA-256, HKDF-SHA256, scrypt + AES-256-GCM, HMAC-SHA1 (TOTP).
use crate::util::{R, err, hex, rand_bytes};
use aes_gcm::Aes256Gcm;
use aes_gcm::aead::{Aead, KeyInit};
use base64::{Engine, engine::general_purpose::STANDARD as B64};
use ed25519_dalek::pkcs8::{
    DecodePrivateKey, DecodePublicKey, EncodePrivateKey, EncodePublicKey,
    spki::der::pem::LineEnding,
};
use ed25519_dalek::{Signature, Signer, SigningKey, VerifyingKey};
use sha2::{Digest, Sha256};

pub fn sha256_hex(b: &[u8]) -> String {
    hex(&Sha256::digest(b))
}
pub fn b64(b: &[u8]) -> String {
    B64.encode(b)
}
pub fn unb64(s: &str) -> R<Vec<u8>> {
    B64.decode(s.trim())
        .map_err(|_| crate::util::Eroare("base64 invalid".into()))
}

pub fn key_from_seed(seed: [u8; 32]) -> SigningKey {
    SigningKey::from_bytes(&seed)
}
pub fn generate_key() -> SigningKey {
    key_from_seed(rand_bytes::<32>())
}
pub fn priv_pem(k: &SigningKey) -> R<String> {
    k.to_pkcs8_pem(LineEnding::LF)
        .map(|z| z.to_string())
        .map_err(|e| crate::util::Eroare(format!("nu pot scrie cheia: {e}")))
}
pub fn pub_pem(v: &VerifyingKey) -> R<String> {
    v.to_public_key_pem(LineEnding::LF)
        .map_err(|e| crate::util::Eroare(format!("nu pot scrie cheia publică: {e}")))
}
pub fn load_priv(pem: &str) -> R<SigningKey> {
    SigningKey::from_pkcs8_pem(pem.trim()).map_err(|_| {
        crate::util::Eroare("cheie privată invalidă (aștept Ed25519 în format PKCS#8 PEM).".into())
    })
}
pub fn load_pub(pem: &str) -> R<VerifyingKey> {
    VerifyingKey::from_public_key_pem(pem.trim()).map_err(|_| {
        crate::util::Eroare("cheie publică invalidă (aștept Ed25519 în format SPKI PEM).".into())
    })
}
/// ID-ul cheii: primii 16 caractere hex din SHA-256 al structurii SPKI DER.
pub fn key_id(v: &VerifyingKey) -> R<String> {
    let der = v
        .to_public_key_der()
        .map_err(|e| crate::util::Eroare(format!("DER: {e}")))?;
    Ok(sha256_hex(der.as_bytes())[..16].to_string())
}
pub fn key_id_of_pub_pem(pem: &str) -> R<String> {
    key_id(&load_pub(pem)?)
}
pub fn sign(k: &SigningKey, msg: &[u8]) -> String {
    b64(&k.sign(msg).to_bytes())
}
pub fn verify(v: &VerifyingKey, msg: &[u8], sig_b64: &str) -> bool {
    let Ok(raw) = unb64(sig_b64) else {
        return false;
    };
    let Ok(arr) = <[u8; 64]>::try_from(raw.as_slice()) else {
        return false;
    };
    v.verify_strict(msg, &Signature::from_bytes(&arr)).is_ok()
}

/// Cheie derivată pe depozit, din cheia principală (HKDF-SHA256, sare „pecete-v1”).
pub fn derive_repo_key(master: &SigningKey, repo: &str, epoch: u32) -> R<SigningKey> {
    let hk = hkdf::Hkdf::<Sha256>::new(Some(b"pecete-v1"), master.as_bytes());
    let mut okm = [0u8; 32];
    hk.expand(
        format!("repo:{}:{}", repo.to_lowercase(), epoch).as_bytes(),
        &mut okm,
    )
    .map_err(|_| crate::util::Eroare("HKDF".into()))?;
    Ok(key_from_seed(okm))
}

// ---------- scrypt + AES-256-GCM ----------
pub fn scrypt_key(pass: &str, salt: &[u8], log_n: u8) -> R<[u8; 32]> {
    let params = scrypt::Params::new(log_n, 8, 1)
        .map_err(|e| crate::util::Eroare(format!("scrypt: {e}")))?;
    let mut out = [0u8; 32];
    scrypt::scrypt(pass.as_bytes(), salt, &params, &mut out)
        .map_err(|e| crate::util::Eroare(format!("scrypt: {e}")))?;
    Ok(out)
}
/// Returnează (ciphertext, tag) separate, ca în fișierele Node.
pub fn aes_seal(key: &[u8; 32], iv: &[u8; 12], plain: &[u8]) -> R<(Vec<u8>, Vec<u8>)> {
    let c = Aes256Gcm::new_from_slice(key).map_err(|_| crate::util::Eroare("cheie AES".into()))?;
    let mut ct = c
        .encrypt(iv.into(), plain)
        .map_err(|_| crate::util::Eroare("criptare eșuată".into()))?;
    let tag = ct.split_off(ct.len() - 16);
    Ok((ct, tag))
}
pub fn aes_open(key: &[u8; 32], iv: &[u8], ct: &[u8], tag: &[u8]) -> Option<Vec<u8>> {
    if iv.len() != 12 || tag.len() != 16 {
        return None;
    }
    let c = Aes256Gcm::new_from_slice(key).ok()?;
    let mut all = ct.to_vec();
    all.extend_from_slice(tag);
    let n = aes_gcm::Nonce::try_from(iv).ok()?;
    c.decrypt(&n, all.as_slice()).ok()
}
pub fn need_len(pass: &str, min: usize, what: &str) -> R<()> {
    if pass.chars().count() < min {
        return err(format!("{what} trebuie să aibă cel puțin {min} caractere."));
    }
    Ok(())
}
pub fn b64url(b: &[u8]) -> String {
    base64::engine::general_purpose::URL_SAFE_NO_PAD.encode(b)
}
