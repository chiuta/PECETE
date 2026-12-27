// SPDX-License-Identifier: Apache-2.0
//! Aplicație-colecție: aplicațiile HTML într-un singur produs instalabil și offline (PWA), în loc de zeci de listări
//! asemănătoare. Port al `collection.mjs`; pagina-hub este aceeași (assets/hub.html).
use crate::quality::rxj;
use crate::util::*;
use flate2::{Compression, write::ZlibEncoder};
use serde_json::{Value, json};
use std::io::Write;
use std::path::{Path, PathBuf};
use unicode_normalization::UnicodeNormalization;

const HUB: &str = include_str!("../assets/hub.html");
fn slug(s: &str) -> String {
    let d: String = s
        .to_lowercase()
        .nfd()
        .filter(|c| !('\u{300}'..='\u{36f}').contains(c))
        .collect();
    let r = rxj(r"^-|-$", false)
        .replace_all(&rxj(r"[^a-z0-9]+", false).replace_all(&d, "-"), "")
        .to_string();
    if r.is_empty() { "app".into() } else { r }
}
fn crc32(b: &[u8]) -> u32 {
    let mut c = 0xffff_ffffu32;
    for &x in b {
        c ^= x as u32;
        for _ in 0..8 {
            c = if c & 1 != 0 {
                0xedb8_8320 ^ (c >> 1)
            } else {
                c >> 1
            };
        }
    }
    !c
}
fn chunk(t: &[u8; 4], data: &[u8]) -> Vec<u8> {
    let mut td = t.to_vec();
    td.extend_from_slice(data);
    let mut o = (data.len() as u32).to_be_bytes().to_vec();
    o.extend_from_slice(&td);
    o.extend_from_slice(&crc32(&td).to_be_bytes());
    o
}
/// Pictogramă PNG fără biblioteci grafice: pătrat rotunjit cu inele și rețea 3×3 de puncte.
pub fn icon_png(size: usize, maskable: bool) -> Vec<u8> {
    let mut px = vec![0u8; size * size * 4];
    let (sz, cx) = (size as f64, size as f64 / 2.0);
    let rr = if maskable { 0.0 } else { sz * 0.22 };
    for y in 0..size {
        for x in 0..size {
            let (xf, yf) = (x as f64, y as f64);
            let (u, v) = (xf / sz, yf / sz);
            let dx = (rr - xf).max(xf - (sz - 1.0 - rr)).max(0.0);
            let dy = (rr - yf).max(yf - (sz - 1.0 - rr)).max(0.0);
            if rr > 0.0 && dx * dx + dy * dy > rr * rr {
                continue;
            }
            let (mut r, mut g, mut b) = (15.0 + 20.0 * v, 20.0 + 30.0 * v, 38.0 + 60.0 * u);
            let d = ((xf - cx).hypot(yf - cx)) / sz;
            let ring = |rad: f64, w: f64| (1.0 - (d - rad).abs() / w).max(0.0);
            let a = ring(0.36, 0.012)
                .max(ring(0.27, 0.01) * 0.7)
                .max(ring(0.18, 0.008) * 0.5);
            r += (232.0 - r) * a;
            g += (181.0 - g) * a;
            b += (92.0 - b) * a;
            for gy in -1..=1 {
                for gx in -1..=1 {
                    let (px0, py0) = (cx + gx as f64 * sz * 0.1, cx + gy as f64 * sz * 0.1);
                    let dd = (xf - px0).hypot(yf - py0) / sz;
                    let dot = ((0.026 - dd) / 0.004).clamp(0.0, 1.0);
                    r += (244.0 - r) * dot;
                    g += (232.0 - g) * dot;
                    b += (200.0 - b) * dot;
                }
            }
            let i = (y * size + x) * 4;
            px[i] = r as u8;
            px[i + 1] = g as u8;
            px[i + 2] = b as u8;
            px[i + 3] = 255;
        }
    }
    let mut raw = Vec::with_capacity((size * 4 + 1) * size);
    for y in 0..size {
        raw.push(0);
        raw.extend_from_slice(&px[y * size * 4..(y + 1) * size * 4]);
    }
    let mut z = ZlibEncoder::new(Vec::new(), Compression::best());
    z.write_all(&raw).unwrap();
    let z = z.finish().unwrap();
    let mut ihdr = Vec::new();
    ihdr.extend_from_slice(&(size as u32).to_be_bytes());
    ihdr.extend_from_slice(&(size as u32).to_be_bytes());
    ihdr.extend_from_slice(&[8, 6, 0, 0, 0]);
    let mut o = vec![137, 80, 78, 71, 13, 10, 26, 10];
    o.extend(chunk(b"IHDR", &ihdr));
    o.extend(chunk(b"IDAT", &z));
    o.extend(chunk(b"IEND", &[]));
    o
}
fn copy_dir(src: &Path, dst: &Path, depth: u32) -> usize {
    if depth > 4 {
        return 0;
    }
    let _ = std::fs::create_dir_all(dst);
    let mut n = 0;
    let Ok(rd) = std::fs::read_dir(src) else {
        return 0;
    };
    let skip_ext = rxj(r"\.(rs|kt|java|swift|lock|toml|gradle)$", true);
    for e in rd.flatten() {
        let name = e.file_name().to_string_lossy().to_string();
        let Ok(ft) = e.file_type() else { continue };
        if [".git", "node_modules", ".github", "target"].contains(&name.as_str()) || ft.is_symlink()
        {
            continue;
        }
        let (s, d) = (e.path(), dst.join(&name));
        if ft.is_dir() {
            n += copy_dir(&s, &d, depth + 1);
        } else if std::fs::metadata(&s)
            .map(|m| m.len() <= 8_000_000)
            .unwrap_or(false)
            && !skip_ext.is_match(&name).unwrap_or(false)
            && std::fs::copy(&s, &d).is_ok()
        {
            n += 1;
        }
    }
    n
}
fn htmls(dir: &Path) -> Vec<String> {
    let re = rxj(r"\.html?$", true);
    let mut v: Vec<String> = std::fs::read_dir(dir)
        .map(|r| {
            r.flatten()
                .filter(|e| e.file_type().map(|t| t.is_file()).unwrap_or(false))
                .map(|e| e.file_name().to_string_lossy().to_string())
                .filter(|n| re.is_match(n).unwrap_or(false))
                .collect()
        })
        .unwrap_or_default();
    v.sort();
    v
}
fn main_html(dir: &Path) -> Option<String> {
    let mut hs = htmls(dir);
    if hs.is_empty() {
        return None;
    }
    if hs.iter().any(|h| h == "index.html") {
        return Some("index.html".into());
    }
    hs.sort_by_key(|h| {
        std::cmp::Reverse(std::fs::metadata(dir.join(h)).map(|m| m.len()).unwrap_or(0))
    });
    hs.into_iter().next()
}
fn title_of(dir: &Path, html: &str, name: &str) -> String {
    std::fs::read_to_string(dir.join(html))
        .ok()
        .and_then(|t| {
            rxj(r"<title>([^<]{1,80})</title>", true)
                .captures(t.as_str())
                .ok()
                .flatten()
                .map(|c| c[1].trim().to_string())
        })
        .filter(|s| !s.is_empty())
        .unwrap_or_else(|| name.to_string())
}
fn blurb(dir: &Path) -> String {
    let rd = rxj(r"^README", true);
    let Some(f) = std::fs::read_dir(dir).ok().and_then(|r| {
        let mut v: Vec<String> = r
            .flatten()
            .map(|e| e.file_name().to_string_lossy().to_string())
            .filter(|n| rd.is_match(n).unwrap_or(false))
            .collect();
        v.sort();
        v.into_iter().next()
    }) else {
        return String::new();
    };
    let Ok(t) = std::fs::read_to_string(dir.join(f)) else {
        return String::new();
    };
    let (junk, ws, url) = (
        rxj(r"[#*_`>\[\]]", false),
        rxj(r"\s+", false),
        rxj(r"^https?:", false),
    );
    let p = rxj(r"\n\s*\n", false)
        .split(&t)
        .flatten()
        .map(|p| junk.replace_all(p, "").trim().to_string())
        .find(|p| p.chars().count() > 40 && !url.is_match(p).unwrap_or(false));
    ws.replace_all(&p.unwrap_or_default(), " ")
        .chars()
        .take(160)
        .collect()
}
fn walk_rel(d: &Path, base: &str, out: &mut Vec<String>) {
    let mut es: Vec<_> = std::fs::read_dir(d)
        .map(|r| r.flatten().collect())
        .unwrap_or_default();
    es.sort_by_key(|e| e.file_name());
    for e in es {
        let r = format!("{base}{}", e.file_name().to_string_lossy());
        if e.file_type().map(|t| t.is_dir()).unwrap_or(false) {
            walk_rel(&e.path(), &format!("{r}/"), out);
        } else {
            out.push(r);
        }
    }
}
fn b36(mut n: u64) -> String {
    if n == 0 {
        return "0".into();
    }
    let mut s = vec![];
    while n > 0 {
        s.push(b"0123456789abcdefghijklmnopqrstuvwxyz"[(n % 36) as usize]);
        n /= 36;
    }
    s.reverse();
    String::from_utf8(s).unwrap()
}
fn pretty1(v: &Value) -> String {
    let s = serde_json::to_string_pretty(v).unwrap();
    let mut o = String::new();
    for l in s.lines() {
        let ind = l.len() - l.trim_start().len();
        o.push_str(&" ".repeat(ind / 2));
        o.push_str(l.trim_start());
        o.push('\n');
    }
    o.trim_end().to_string()
}

/// apps: [{name, dir, tags?}]; opts: title, version. Returnează {out, count, skipped, apps}.
pub fn build_collection(
    apps: &[(String, PathBuf, Vec<String>)],
    out: &Path,
    title: &str,
    version: &str,
) -> R<Value> {
    let _ = std::fs::remove_dir_all(out);
    std::fs::create_dir_all(out.join("apps"))?;
    let (mut list, mut skipped, mut used): (Vec<Value>, Vec<Value>, Vec<String>) =
        (vec![], vec![], vec![]);
    for (name, dir, tags) in apps {
        let Some(html) = main_html(dir) else {
            skipped.push(json!({"name": name, "why": "nu are fișier HTML în rădăcină"}));
            continue;
        };
        let mut s = slug(name);
        let mut n = 2;
        while used.contains(&s) {
            s = format!("{}-{n}", slug(name));
            n += 1;
        }
        used.push(s.clone());
        copy_dir(dir, &out.join("apps").join(&s), 0);
        list.push(json!({"slug": s, "name": name, "title": title_of(dir, &html, name), "entry": html, "desc": blurb(dir), "tags": tags, "size": std::fs::metadata(dir.join(&html)).map(|m| m.len()).unwrap_or(0)}));
    }
    list.sort_by(|a, b| {
        crate::score::locale_cmp(
            a["title"].as_str().unwrap_or(""),
            b["title"].as_str().unwrap_or(""),
        )
    });
    let t = if title.is_empty() { "Colecția" } else { title };
    std::fs::write(
        out.join("apps.json"),
        pretty1(&json!({"title": t, "version": version, "apps": list})),
    )?;
    for (f, sz, mk) in [
        ("icon-192.png", 192, false),
        ("icon-512.png", 512, false),
        ("icon-maskable-512.png", 512, true),
    ] {
        std::fs::write(out.join(f), icon_png(sz, mk))?;
    }
    std::fs::write(
        out.join("manifest.webmanifest"),
        pretty1(
            &json!({"name": t, "short_name": t.chars().take(12).collect::<String>(), "start_url": "./", "scope": "./", "display": "standalone", "background_color": "#0f1420", "theme_color": "#0f1420", "lang": "ro",
        "description": format!("Colecție de {} aplicații care merg complet offline, fără cont și fără urmărire.", list.len()),
        "icons": [{"src": "icon-192.png", "sizes": "192x192", "type": "image/png"}, {"src": "icon-512.png", "sizes": "512x512", "type": "image/png"}, {"src": "icon-maskable-512.png", "sizes": "512x512", "type": "image/png", "purpose": "maskable"}]}),
        ),
    )?;
    std::fs::write(
        out.join("index.html"),
        HUB.replace("\r\n", "\n").replace(
            "@@TITLE@@",
            &t.replace('&', "&amp;")
                .replace('<', "&lt;")
                .replace('>', "&gt;")
                .replace('"', "&quot;")
                .replace('\'', "&#39;"),
        ),
    )?;
    let mut files = vec![];
    walk_rel(out, "", &mut files);
    let mut pre = vec!["./".to_string()];
    pre.extend(
        files
            .iter()
            .filter(|f| *f != "sw.js")
            .map(|f| format!("./{f}")),
    );
    std::fs::write(
        out.join("sw.js"),
        format!(
            "// Serviciu offline: păstrează colecția în memorie ca să meargă fără rețea.\nconst V='coll-{}';const FILES={};\nself.addEventListener('install',e=>{{e.waitUntil(caches.open(V).then(c=>c.addAll(FILES)).then(()=>self.skipWaiting()))}});\nself.addEventListener('activate',e=>{{e.waitUntil(caches.keys().then(k=>Promise.all(k.filter(x=>x!==V).map(x=>caches.delete(x)))).then(()=>self.clients.claim()))}});\nself.addEventListener('fetch',e=>{{if(e.request.method!=='GET')return;e.respondWith(caches.match(e.request,{{ignoreSearch:true}}).then(r=>r||fetch(e.request)))}});\n",
            b36(now_ms() as u64),
            json!(pre)
        ),
    )?;
    std::fs::write(
        out.join("LEGAL.txt"),
        format!(
            "{t}\nLicență: Apache-2.0 pentru colecție; fiecare aplicație păstrează licența din propriul depozit.\nNu colectează date, nu are cont, nu folosește analitice și nu face cereri în afara acestei aplicații.\n"
        ),
    )?;
    Ok(json!({"out": out.to_string_lossy(), "count": list.len(), "skipped": skipped, "apps": list}))
}
