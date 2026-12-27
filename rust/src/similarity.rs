// SPDX-License-Identifier: Apache-2.0
//! Detector de asemănare între aplicații (risc „conținut similar”) și semnale de funcții native.
//! Amprentă = schițe bottom-k din liniile de cod, din textul README și din hash-urile fișierelor.
use fancy_regex::Regex;
use serde_json::{Value, json};
use sha1::{Digest, Sha1};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};

const SKIP: [&str; 8] = [
    ".git",
    "node_modules",
    "target",
    "build",
    "dist",
    ".gradle",
    "Pods",
    "vendor",
];
const SKIP2: &str = ".github";
const CODE: [&str; 12] = [
    "html", "htm", "js", "mjs", "ts", "css", "rs", "kt", "java", "swift", "xml", "json",
];
const K: usize = 256;

fn h32(s: &str) -> u32 {
    let d = Sha1::digest(s.as_bytes());
    u32::from_be_bytes([d[0], d[1], d[2], d[3]])
}
fn walk(d: &Path, out: &mut Vec<PathBuf>, depth: usize) {
    if depth > 6 || out.len() > 3000 {
        return;
    }
    let Ok(rd) = std::fs::read_dir(d) else { return };
    let mut es: Vec<_> = rd.flatten().collect();
    es.sort_by_key(|e| e.file_name());
    for e in es {
        let n = e.file_name().to_string_lossy().to_string();
        if SKIP.contains(&n.as_str()) || n == SKIP2 {
            continue;
        }
        let Ok(ft) = e.file_type() else { continue };
        if ft.is_symlink() {
            continue;
        }
        if ft.is_dir() {
            walk(&e.path(), out, depth + 1)
        } else {
            out.push(e.path())
        }
    }
}
fn bottom_k(set: impl IntoIterator<Item = u32>, k: usize) -> Vec<u32> {
    let mut v: Vec<u32> = set
        .into_iter()
        .collect::<HashSet<_>>()
        .into_iter()
        .collect();
    v.sort_unstable();
    v.truncate(k);
    v
}
fn rx(p: &str) -> Regex {
    Regex::new(p).unwrap()
}

/// Semnale că aplicația HTML face ceva ce un site simplu nu face.
pub fn native_signals(html: &str) -> Vec<&'static str> {
    let t: String = html.chars().take(2_000_000).collect();
    let tests: [(&str, &str); 12] = [
        (
            r"serviceWorker\s*\.\s*register|navigator\.serviceWorker",
            "service worker (offline)",
        ),
        (
            r#"rel=["']manifest["']|manifest\.webmanifest"#,
            "manifest web (instalabilă)",
        ),
        (
            r#"(?i)showOpenFilePicker|showSaveFilePicker|showDirectoryPicker|<input[^>]{0,200}type=["']file["']"#,
            "lucru cu fișiere locale",
        ),
        (
            r"indexedDB|localforage|openDatabase\s*\(",
            "date locale persistente (IndexedDB)",
        ),
        (
            r"Notification\.requestPermission|new Notification\s*\(",
            "notificări",
        ),
        (
            r"getUserMedia|MediaRecorder|SpeechRecognition|webkitSpeechRecognition",
            "microfon / cameră / voce",
        ),
        (
            r"navigator\.share\s*\(|navigator\.clipboard",
            "partajare / clipboard",
        ),
        (
            r"new\s+Worker\s*\(|WebAssembly\.|OffscreenCanvas",
            "calcul în fundal / WebAssembly",
        ),
        (
            r#"getContext\(\s*["'](webgl2?|webgpu)["']|navigator\.gpu"#,
            "grafică 3D (WebGL/WebGPU)",
        ),
        (
            r"AudioContext|webkitAudioContext|speechSynthesis",
            "sunet / sinteză vocală",
        ),
        (
            r"navigator\.(geolocation|bluetooth|usb|serial)|DeviceOrientationEvent|DeviceMotionEvent",
            "senzori / dispozitive",
        ),
        (
            r"Blob\s*\([\s\S]{0,200}download=|URL\.createObjectURL",
            "export de fișiere",
        ),
    ];
    tests
        .iter()
        .filter(|(p, _)| rx(p).is_match(&t).unwrap_or(false))
        .map(|(_, n)| *n)
        .collect()
}

pub fn fingerprint(dir: &Path, readme_text: Option<&str>) -> Value {
    let mut files = vec![];
    walk(dir, &mut files, 0);
    let (mut lines, mut fh, mut fh_order): (HashSet<u32>, HashSet<String>, Vec<String>) =
        (HashSet::new(), HashSet::new(), vec![]);
    let (mut bytes, mut n_lines) = (0usize, 0usize);
    let mut nat: Vec<&'static str> = vec![];
    let ws = rx(r"\s+");
    for f in &files {
        let ext = f
            .extension()
            .map(|e| e.to_string_lossy().to_lowercase())
            .unwrap_or_default();
        if !CODE.contains(&ext.as_str()) {
            continue;
        }
        let Ok(md) = std::fs::metadata(f) else {
            continue;
        };
        if md.len() > 3_000_000 {
            continue;
        }
        let Ok(raw) = std::fs::read(f) else { continue };
        let txt = String::from_utf8_lossy(&raw).to_string();
        bytes += txt.chars().count();
        if md.len() >= 300 && ext != "json" {
            let d = Sha1::digest(txt.as_bytes());
            let h: String =
                d.iter().map(|b| format!("{b:02x}")).collect::<String>()[..12].to_string();
            if fh.insert(h.clone()) {
                fh_order.push(h);
            }
        }
        for l in txt.split('\n') {
            let l = ws.replace_all(l.trim(), " ").to_string();
            if l.chars().count() >= 20 {
                lines.insert(h32(&l));
                n_lines += 1;
            }
        }
        if ["html", "htm", "js"].contains(&ext.as_str()) {
            for s in native_signals(&txt) {
                if !nat.contains(&s) {
                    nat.push(s);
                }
            }
        }
    }
    let readme: String = match readme_text {
        Some(t) => t.to_string(),
        None => {
            let r = rx(r"(?i)(^|[\\/])README(\.\w+)?$");
            files
                .iter()
                .find(|p| {
                    r.is_match(&*p.strip_prefix(dir).unwrap_or(p).to_string_lossy())
                        .unwrap_or(false)
                })
                .map(|p| {
                    String::from_utf8_lossy(&std::fs::read(p).unwrap_or_default())
                        .chars()
                        .take(20000)
                        .collect()
                })
                .unwrap_or_default()
        }
    };
    let clean = rx(r"[^\p{L}\p{N}\s]")
        .replace_all(&readme.to_lowercase(), " ")
        .to_string();
    let words: Vec<&str> = clean.split_whitespace().collect();
    let mut sh: HashSet<u32> = HashSet::new();
    if words.len() >= 5 {
        for i in 0..=words.len() - 5 {
            sh.insert(h32(&words[i..i + 5].join(" ")));
        }
    }
    fh_order.truncate(400);
    json!({"v": 1, "bytes": bytes, "nLines": n_lines, "lines": bottom_k(lines, K), "readme": bottom_k(sh, 128), "files": fh_order, "native": nat})
}

fn arr(v: &Value) -> Vec<u32> {
    v.as_array()
        .map(|a| {
            a.iter()
                .filter_map(|x| x.as_u64().map(|n| n as u32))
                .collect()
        })
        .unwrap_or_default()
}
/// Estimare Jaccard între două schițe bottom-k.
pub fn jaccard(a: &[u32], b: &[u32], k: usize) -> f64 {
    if a.is_empty() || b.is_empty() {
        return 0.0;
    }
    let (sa, sb): (HashSet<u32>, HashSet<u32>) =
        (a.iter().copied().collect(), b.iter().copied().collect());
    let u = bottom_k(a.iter().chain(b.iter()).copied(), k.min(a.len() + b.len()));
    let both = u
        .iter()
        .filter(|x| sa.contains(x) && sb.contains(x))
        .count();
    if u.is_empty() {
        0.0
    } else {
        both as f64 / u.len() as f64
    }
}
fn overlap(a: &[String], b: &[String]) -> f64 {
    if a.is_empty() || b.is_empty() {
        return 0.0;
    }
    let sb: HashSet<&String> = b.iter().collect();
    let n = a.iter().filter(|x| sb.contains(x)).count();
    n as f64 / a.len().min(b.len()) as f64
}
fn r2(x: f64) -> f64 {
    (x * 100.0).round() / 100.0
}

/// fps: {nume: amprentă}. Perechi, scor pe aplicație și partea de „șablon comun”.
pub fn compare(fps: &BTreeMap<String, Value>) -> Value {
    let names: Vec<&String> = fps.keys().collect();
    let mut per: HashMap<&String, (f64, Option<&String>, f64)> =
        names.iter().map(|n| (*n, (0.0, None, 0.0))).collect();
    let mut freq: HashMap<u32, usize> = HashMap::new();
    for n in &names {
        for x in arr(&fps[*n]["lines"]) {
            *freq.entry(x).or_insert(0) += 1;
        }
    }
    for n in &names {
        let l = arr(&fps[*n]["lines"]);
        per.get_mut(n).unwrap().2 = if l.is_empty() {
            0.0
        } else {
            l.iter()
                .filter(|x| freq.get(x).copied().unwrap_or(0) >= 4)
                .count() as f64
                / l.len() as f64
        };
    }
    let strs = |v: &Value| -> Vec<String> {
        v.as_array()
            .map(|a| {
                a.iter()
                    .filter_map(|x| x.as_str().map(String::from))
                    .collect()
            })
            .unwrap_or_default()
    };
    let mut pairs: Vec<(f64, Value)> = vec![];
    for i in 0..names.len() {
        for j in i + 1..names.len() {
            let (a, b) = (&fps[names[i]], &fps[names[j]]);
            let code = jaccard(&arr(&a["lines"]), &arr(&b["lines"]), K);
            let text = jaccard(&arr(&a["readme"]), &arr(&b["readme"]), K);
            let files = overlap(&strs(&a["files"]), &strs(&b["files"]));
            let score = code.max(text * 0.9).max(files);
            if score >= 0.2 {
                pairs.push((score, json!({"a": names[i], "b": names[j], "score": r2(score), "code": r2(code), "text": r2(text), "files": r2(files)})));
            }
            for (x, y) in [(names[i], names[j]), (names[j], names[i])] {
                let e = per.get_mut(x).unwrap();
                if score > e.0 {
                    e.0 = r2(score);
                    e.1 = Some(y);
                }
            }
        }
    }
    pairs.sort_by(|p, q| q.0.partial_cmp(&p.0).unwrap_or(std::cmp::Ordering::Equal));
    let per_json: serde_json::Map<String, Value> = names
        .iter()
        .map(|n| {
            let e = &per[*n];
            (
                (*n).clone(),
                json!({"max": e.0, "with": e.1, "common": e.2}),
            )
        })
        .collect();
    json!({"pairs": pairs.into_iter().map(|p| p.1).collect::<Vec<_>>(), "per": per_json})
}
pub fn risk_level(s: f64) -> &'static str {
    if s >= 0.8 {
        "foarte mare"
    } else if s >= 0.6 {
        "mare"
    } else if s >= 0.4 {
        "mediu"
    } else if s >= 0.2 {
        "mic"
    } else {
        "neglijabil"
    }
}
