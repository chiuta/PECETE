// SPDX-License-Identifier: Apache-2.0
//! Jurnal local de transparență pentru semnături (`siglog.jsonl`), arbore Merkle în stil RFC 6962.
//!
//! ATENȚIE, limite asumate: este un jurnal cu un singur martor, găzduit local de cel care semnează.
//! NU este un jurnal de transparență terț (nu are monitori sau martori independenți) și NU
//! înlocuiește Sigstore/Rekor. Cine controlează directorul poate rescrie tot fișierul; jurnalul
//! detectează doar re-semnări tăcute și chei revocate, iar rădăcina publicată în altă parte
//! (ancorată extern) face rescrierea ulterioară detectabilă.
use crate::crypto::sha256_hex;
use crate::util::{Eroare, R, hex};
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::io::Write;
use std::path::{Path, PathBuf};

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct Leaf {
    pub repo: String,
    pub tag: String,
    #[serde(rename = "keyId")]
    pub key_id: String,
    #[serde(rename = "sumsSha256")]
    pub sums_sha256: String,
    pub at: String,
}

impl Leaf {
    /// Octeții canonici ai frunzei (JSON compact, ordinea câmpurilor fixă).
    pub fn bytes(&self) -> Vec<u8> {
        serde_json::to_vec(self).unwrap_or_default()
    }
}

pub type Hash = [u8; 32];

fn log_path(dir: &Path) -> PathBuf {
    dir.join("siglog.jsonl")
}
fn io<T>(r: std::io::Result<T>) -> R<T> {
    r.map_err(|e| Eroare(format!("siglog: {e}")))
}

pub fn leaf_hash(bytes: &[u8]) -> Hash {
    let mut h = Sha256::new();
    h.update([0u8]);
    h.update(bytes);
    h.finalize().into()
}
pub fn node_hash(l: &Hash, r: &Hash) -> Hash {
    let mut h = Sha256::new();
    h.update([1u8]);
    h.update(l);
    h.update(r);
    h.finalize().into()
}
fn empty_root() -> Hash {
    Sha256::digest([]).into()
}

/// Cea mai mare putere a lui 2 strict mai mică decât n (n >= 2).
fn split(n: usize) -> usize {
    let mut k = 1;
    while k * 2 < n {
        k *= 2;
    }
    k
}

pub fn merkle_root(hs: &[Hash]) -> Hash {
    match hs.len() {
        0 => empty_root(),
        1 => hs[0],
        n => {
            let k = split(n);
            node_hash(&merkle_root(&hs[..k]), &merkle_root(&hs[k..]))
        }
    }
}

fn path(m: usize, hs: &[Hash]) -> Vec<Hash> {
    let n = hs.len();
    if n <= 1 {
        return vec![];
    }
    let k = split(n);
    if m < k {
        let mut p = path(m, &hs[..k]);
        p.push(merkle_root(&hs[k..]));
        p
    } else {
        let mut p = path(m - k, &hs[k..]);
        p.push(merkle_root(&hs[..k]));
        p
    }
}

/// Citește toate frunzele (linii goale ignorate).
pub fn read_leaves(dir: &Path) -> R<Vec<Leaf>> {
    let p = log_path(dir);
    if !p.exists() {
        return Ok(vec![]);
    }
    let s = io(std::fs::read_to_string(&p))?;
    s.lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| {
            serde_json::from_str::<Leaf>(l)
                .map_err(|e| Eroare(format!("siglog: linie invalidă: {e}")))
        })
        .collect()
}

fn hashes(dir: &Path) -> R<Vec<Hash>> {
    Ok(read_leaves(dir)?
        .iter()
        .map(|l| leaf_hash(&l.bytes()))
        .collect())
}

/// Adaugă o frunză (doar la sfârșit); întoarce indexul ei.
pub fn append(dir: &Path, leaf: &Leaf) -> R<usize> {
    let idx = read_leaves(dir)?.len();
    io(std::fs::create_dir_all(dir))?;
    let mut f = io(std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(log_path(dir)))?;
    let line = serde_json::to_string(leaf).map_err(|e| Eroare(e.to_string()))?;
    io(writeln!(f, "{line}"))?;
    Ok(idx)
}

/// Rădăcina Merkle (hex) și dimensiunea jurnalului.
pub fn root(dir: &Path) -> R<(String, usize)> {
    let h = hashes(dir)?;
    Ok((hex(&merkle_root(&h)), h.len()))
}

/// Calea de audit (RFC 6962 §2.1.1) pentru frunza `index`.
pub fn inclusion_proof(dir: &Path, index: usize) -> R<Vec<Hash>> {
    let h = hashes(dir)?;
    if index >= h.len() {
        return Err(Eroare("siglog: index în afara jurnalului".into()));
    }
    Ok(path(index, &h))
}

/// Verifică includerea (RFC 9162 §2.1.3.2) a frunzei `leaf_bytes` pe poziția `index` într-un arbore de `size` frunze.
pub fn verify_inclusion(
    leaf_bytes: &[u8],
    index: usize,
    size: usize,
    proof: &[Hash],
    root: &Hash,
) -> bool {
    if index >= size {
        return false;
    }
    let (mut fnn, mut sn) = (index, size - 1);
    let mut r = leaf_hash(leaf_bytes);
    for p in proof {
        if sn == 0 {
            return false;
        }
        if fnn & 1 == 1 || fnn == sn {
            r = node_hash(p, &r);
            if fnn & 1 == 0 {
                while fnn & 1 == 0 && fnn != 0 {
                    fnn >>= 1;
                    sn >>= 1;
                }
            }
        } else {
            r = node_hash(&r, p);
        }
        fnn >>= 1;
        sn >>= 1;
    }
    sn == 0 && &r == root
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Finding {
    /// Același repo+tag, alt sumsSha256: re-semnare tăcută.
    Resigned {
        repo: String,
        tag: String,
        first_index: usize,
        other_index: usize,
    },
    /// Frunză semnată cu o cheie revocată.
    RevokedKey { index: usize, key_id: String },
}

pub fn check(dir: &Path, revoked_key_ids: &[String]) -> R<Vec<Finding>> {
    let leaves = read_leaves(dir)?;
    let mut out = vec![];
    for (i, l) in leaves.iter().enumerate() {
        if let Some(j) = leaves[..i]
            .iter()
            .position(|o| o.repo == l.repo && o.tag == l.tag)
        {
            if leaves[j].sums_sha256 != l.sums_sha256 {
                out.push(Finding::Resigned {
                    repo: l.repo.clone(),
                    tag: l.tag.clone(),
                    first_index: j,
                    other_index: i,
                });
            }
        }
        if revoked_key_ids.iter().any(|k| k == &l.key_id) {
            out.push(Finding::RevokedKey {
                index: i,
                key_id: l.key_id.clone(),
            });
        }
    }
    Ok(out)
}

/// Amprentă scurtă a unei frunze (pentru afișare).
pub fn leaf_id(l: &Leaf) -> String {
    sha256_hex(&l.bytes())
}
