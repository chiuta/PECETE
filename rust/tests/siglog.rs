// SPDX-License-Identifier: Apache-2.0
use pecete::siglog::*;
use sha2::{Digest, Sha256};

fn tmp(n: &str) -> std::path::PathBuf {
    let d = std::env::temp_dir().join(format!("siglog_{n}_{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&d);
    d
}
fn leaf(i: usize) -> Leaf {
    Leaf {
        repo: format!("r{i}"),
        tag: "v1".into(),
        key_id: "k1".into(),
        sums_sha256: format!("{i:064x}"),
        at: "2026-01-01T00:00:00Z".into(),
    }
}
fn h(parts: &[&[u8]]) -> [u8; 32] {
    let mut s = Sha256::new();
    for p in parts {
        s.update(p);
    }
    s.finalize().into()
}
// naiv: MTH(D[n]) cu k = cea mai mare putere a lui 2 < n
fn naive(d: &[Vec<u8>]) -> [u8; 32] {
    if d.len() == 1 {
        return h(&[&[0], &d[0]]);
    }
    let mut k = 1;
    while k * 2 < d.len() {
        k *= 2;
    }
    h(&[&[1], &naive(&d[..k]), &naive(&d[k..])])
}
fn build(n: &str, c: usize) -> (std::path::PathBuf, Vec<Vec<u8>>) {
    let d = tmp(n);
    let mut bs = vec![];
    for i in 0..c {
        append(&d, &leaf(i)).unwrap();
        bs.push(leaf(i).bytes());
    }
    (d, bs)
}

#[test]
fn root_vectors() {
    for c in [1usize, 2, 3, 7] {
        let (d, bs) = build(&format!("root{c}"), c);
        let (r, n) = root(&d).unwrap();
        assert_eq!(n, c);
        assert_eq!(
            r,
            naive(&bs)
                .iter()
                .map(|b| format!("{b:02x}"))
                .collect::<String>()
        );
    }
}

#[test]
fn inclusion_all_indices_and_tamper() {
    for c in [1usize, 2, 3, 5, 7, 8] {
        let (d, bs) = build(&format!("inc{c}"), c);
        let (r, n) = root(&d).unwrap();
        let rb: [u8; 32] = naive(&bs);
        assert_eq!(r.len(), 64);
        for i in 0..c {
            let p = inclusion_proof(&d, i).unwrap();
            assert!(verify_inclusion(&bs[i], i, n, &p, &rb), "c={c} i={i}");
            let mut bad = bs[i].clone();
            bad[3] ^= 1;
            assert!(!verify_inclusion(&bad, i, n, &p, &rb));
            if c > 1 {
                assert!(!verify_inclusion(&bs[i], (i + 1) % c, n, &p, &rb) || c == 1);
            }
        }
    }
}

#[test]
fn resign_detected() {
    let d = tmp("resign");
    append(&d, &leaf(1)).unwrap();
    let mut same = leaf(1);
    same.at = "x".into();
    append(&d, &same).unwrap();
    assert!(check(&d, &[]).unwrap().is_empty());
    let mut other = leaf(1);
    other.sums_sha256 = "ff".repeat(32);
    append(&d, &other).unwrap();
    let f = check(&d, &[]).unwrap();
    assert_eq!(
        f,
        vec![Finding::Resigned {
            repo: "r1".into(),
            tag: "v1".into(),
            first_index: 0,
            other_index: 2
        }]
    );
}

#[test]
fn revoked_detected() {
    let d = tmp("rev");
    append(&d, &leaf(1)).unwrap();
    let mut l = leaf(2);
    l.key_id = "bad".into();
    append(&d, &l).unwrap();
    let f = check(&d, &["bad".to_string()]).unwrap();
    assert_eq!(
        f,
        vec![Finding::RevokedKey {
            index: 1,
            key_id: "bad".into()
        }]
    );
}
