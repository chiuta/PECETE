// SPDX-License-Identifier: Apache-2.0
//! Capturi de ecran și pictograme la dimensiunile magazinelor, cu Chrome/Chromium/Edge instalat (mod headless).
//! Aplicațiile HTML se fotografiază direct; pentru restul se compun imaginile pe care le ai.
use crate::collection::icon_png;
use crate::crypto::b64;
use crate::util::*;
use serde_json::{Value, json};
use std::path::{Path, PathBuf};

pub fn presets() -> Value {
    json!({
    "play": [{"id": "telefon", "w": 1080, "h": 1920, "note": "Telefon: 2 până la 8 capturi, raport maxim 2:1"}, {"id": "tableta-7", "w": 1200, "h": 1920, "note": "Tabletă 7 inch (opțional)"}, {"id": "tableta-10", "w": 1600, "h": 2560, "note": "Tabletă 10 inch (opțional)"}, {"id": "grafica-prezentare", "w": 1024, "h": 500, "note": "Grafică de prezentare (obligatorie)", "banner": true}],
    "appstore": [{"id": "iphone-6.9", "w": 1320, "h": 2868, "note": "iPhone 6,9 inch"}, {"id": "iphone-6.5", "w": 1284, "h": 2778, "note": "iPhone 6,5 inch"}, {"id": "ipad-13", "w": 2064, "h": 2752, "note": "iPad 13 inch"}, {"id": "ipad-12.9", "w": 2048, "h": 2732, "note": "iPad 12,9 inch"}],
    "msstore": [{"id": "desktop", "w": 1920, "h": 1080, "note": "Capturi desktop (cel puțin una)"}, {"id": "caseta-1x1", "w": 1080, "h": 1080, "note": "Imagine pătrată pentru listare", "banner": true}],
    "social": [{"id": "previzualizare", "w": 1200, "h": 630, "note": "Previzualizare pentru site și rețele", "banner": true}] })
}
pub fn icon_sizes(store: &str) -> &'static [u32] {
    match store {
        "play" => &[512],
        "appstore" => &[1024],
        "msstore" => &[44, 50, 71, 150, 300, 310],
        "extensions" => &[16, 32, 48, 128],
        _ => &[],
    }
}

pub fn find_browser() -> Option<String> {
    if let Ok(e) = std::env::var("PECETE_BROWSER") {
        if Path::new(&e).exists() {
            return Some(e);
        }
    }
    let c: &[&str] = if cfg!(windows) {
        &[
            "C:/Program Files/Google/Chrome/Application/chrome.exe",
            "C:/Program Files (x86)/Google/Chrome/Application/chrome.exe",
            "C:/Program Files (x86)/Microsoft/Edge/Application/msedge.exe",
            "C:/Program Files/Microsoft/Edge/Application/msedge.exe",
        ]
    } else if cfg!(target_os = "macos") {
        &[
            "/Applications/Google Chrome.app/Contents/MacOS/Google Chrome",
            "/Applications/Chromium.app/Contents/MacOS/Chromium",
            "/Applications/Microsoft Edge.app/Contents/MacOS/Microsoft Edge",
        ]
    } else {
        &[
            "/usr/bin/google-chrome",
            "/usr/bin/google-chrome-stable",
            "/usr/bin/chromium",
            "/usr/bin/chromium-browser",
            "/snap/bin/chromium",
            "/usr/bin/microsoft-edge",
        ]
    };
    c.iter()
        .find(|p| Path::new(p).exists())
        .map(|s| s.to_string())
}
pub fn file_url(p: &Path) -> String {
    let abs = std::fs::canonicalize(p).unwrap_or_else(|_| p.to_path_buf());
    let s = abs.to_string_lossy().replace('\\', "/");
    let s = s.trim_start_matches("//?/").to_string();
    let enc: String = s
        .bytes()
        .map(|b| {
            if b.is_ascii_alphanumeric() || b"/-_.~:".contains(&b) {
                (b as char).to_string()
            } else {
                format!("%{b:02X}")
            }
        })
        .collect();
    if enc.starts_with('/') {
        format!("file://{enc}")
    } else {
        format!("file:///{enc}")
    }
}
/// Fotografiază o adresă (file:// sau http://127.0.0.1) la dimensiunea cerută.
pub fn shoot(url: &str, out: &Path, w: u32, h: u32, wait: u32) -> Result<(), String> {
    let bin = find_browser().ok_or(
        "Nu am găsit Chrome, Chromium sau Edge. Instalează unul sau setează PECETE_BROWSER.",
    )?;
    let prof = std::env::temp_dir().join(format!(
        "pecete-chrome-{}-{}",
        std::process::id(),
        rand_hex::<4>()
    ));
    let _ = std::fs::create_dir_all(&prof);
    let args: Vec<String> = [
        "--headless=new",
        "--no-sandbox",
        "--disable-gpu",
        "--hide-scrollbars",
        "--force-device-scale-factor=1",
    ]
    .iter()
    .map(|s| s.to_string())
    .chain([
        format!("--user-data-dir={}", prof.display()),
        format!("--window-size={w},{h}"),
        format!("--virtual-time-budget={wait}"),
        format!("--screenshot={}", out.display()),
        url.to_string(),
    ])
    .collect();
    let _ = std::fs::remove_file(out);
    let r = crate::gui::run(&bin, &args, None, 45);
    let _ = std::fs::remove_dir_all(&prof);
    if !out.exists() || std::fs::metadata(out).map(|m| m.len()).unwrap_or(0) < 200 {
        let tail: Vec<&str> = r.err.lines().rev().take(2).collect();
        return Err(format!(
            "Captura nu s-a creat. {}",
            tail.into_iter().rev().collect::<Vec<_>>().join(" ")
        ));
    }
    Ok(())
}
fn data_uri(p: &Path) -> String {
    let mime = match p
        .extension()
        .and_then(|e| e.to_str())
        .map(|e| e.to_lowercase())
        .as_deref()
    {
        Some("png") => "image/png",
        Some("jpg") | Some("jpeg") => "image/jpeg",
        Some("webp") => "image/webp",
        _ => "image/png",
    };
    format!(
        "data:{mime};base64,{}",
        b64(&std::fs::read(p).unwrap_or_default())
    )
}
fn esc(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}
/// Pagină de compoziție: imaginea ta într-un cadru, cu titlu opțional, pe fundal color.
pub fn compose_html(
    w: u32,
    h: u32,
    image: &str,
    caption: &str,
    bg: Option<(&str, &str)>,
    banner: bool,
) -> String {
    let (b0, b1) = bg.unwrap_or(("#0f1b2e", "#2c4066"));
    let cap = if caption.is_empty() {
        String::new()
    } else {
        format!("<h1>{}</h1>", esc(caption))
    };
    let m = w.min(h) as f64;
    let pad = (m * 0.06).round() as i64;
    let fs = (m * if banner { 0.07 } else { 0.055 }).round() as i64;
    let layout = if banner {
        format!("flex-direction:row;align-items:center;justify-content:center;gap:{pad}px")
    } else {
        format!(
            "flex-direction:column;align-items:center;justify-content:flex-start;gap:{}px",
            (pad as f64 * 0.6).round() as i64
        )
    };
    let maxw = if banner {
        (w as f64 * 0.42).round() as i64
    } else {
        (w as f64 * 0.86).round() as i64
    };
    let (ai, ta) = if banner {
        ("center", "left")
    } else {
        ("flex-start", "center")
    };
    let radius = (m * 0.03).round() as i64;
    let half = pad as f64 / 2.0;
    let big = pad as f64 * 1.4;
    format!(
        "<!doctype html><meta charset=\"utf-8\"><style>\nhtml,body{{margin:0;width:{w}px;height:{h}px;overflow:hidden}}\nbody{{background:linear-gradient(160deg,{b0},{b1});display:flex;{layout};padding:{pad}px;box-sizing:border-box;font-family:system-ui,Segoe UI,Roboto,sans-serif;color:#fff}}\nh1{{margin:0;font-size:{fs}px;line-height:1.15;font-weight:700;text-align:{ta};max-width:{maxw}px}}\n.f{{flex:1;min-height:0;min-width:0;display:flex;align-items:{ai};justify-content:center}}\nimg{{max-width:100%;max-height:100%;border-radius:{radius}px;box-shadow:0 {half}px {big}px rgba(0,0,0,.45);object-fit:contain}}\n</style>{cap}<div class=\"f\"><img src=\"{image}\"></div>"
    )
}
fn tmpdir(tag: &str) -> PathBuf {
    let d = std::env::temp_dir().join(format!(
        "pecete-{tag}-{}-{}",
        std::process::id(),
        rand_hex::<4>()
    ));
    let _ = std::fs::create_dir_all(&d);
    d
}

/// App HTML -> capturi pentru fiecare presetare cerută.
pub fn capture_app(
    html: &Path,
    out_dir: &Path,
    stores: &[String],
    caption: &str,
    wait: u32,
) -> Result<Vec<Value>, String> {
    std::fs::create_dir_all(out_dir).map_err(|e| e.to_string())?;
    let tmp = tmpdir("shot");
    let mut made = vec![];
    let p = presets();
    let res = (|| -> Result<(), String> {
        let raw = tmp.join("raw.png");
        for st in stores {
            for pr in p[st.as_str()].as_array().cloned().unwrap_or_default() {
                let (w, h) = (
                    pr["w"].as_u64().unwrap() as u32,
                    pr["h"].as_u64().unwrap() as u32,
                );
                let dir = out_dir.join(st);
                std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
                let out = dir.join(format!("{}-1.png", pr["id"].as_str().unwrap()));
                if pr["banner"] == true {
                    shoot(&file_url(html), &raw, 1280, 800, wait)?;
                    let page = tmp.join("c.html");
                    std::fs::write(
                        &page,
                        compose_html(w, h, &data_uri(&raw), caption, None, true),
                    )
                    .map_err(|e| e.to_string())?;
                    shoot(&file_url(&page), &out, w, h, 500)?;
                } else {
                    shoot(&file_url(html), &out, w, h, wait)?;
                }
                made.push(json!({"store": st, "preset": pr["id"], "w": w, "h": h, "file": out.to_string_lossy()}));
            }
        }
        Ok(())
    })();
    let _ = std::fs::remove_dir_all(&tmp);
    res.map(|_| made)
}
/// Imagini existente (capturi făcute de tine) -> presetări, cu titlu opțional.
pub fn compose_images(
    images: &[PathBuf],
    out_dir: &Path,
    stores: &[String],
    captions: &[String],
) -> Result<Vec<Value>, String> {
    std::fs::create_dir_all(out_dir).map_err(|e| e.to_string())?;
    let tmp = tmpdir("cmp");
    let mut made = vec![];
    let p = presets();
    let res = (|| -> Result<(), String> {
        for st in stores {
            for pr in p[st.as_str()].as_array().cloned().unwrap_or_default() {
                let (w, h) = (
                    pr["w"].as_u64().unwrap() as u32,
                    pr["h"].as_u64().unwrap() as u32,
                );
                let dir = out_dir.join(st);
                std::fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
                for (i, img) in
                    images
                        .iter()
                        .enumerate()
                        .take(if pr["banner"] == true { 1 } else { 8 })
                {
                    let page = tmp.join(format!("c{i}.html"));
                    let out = dir.join(format!("{}-{}.png", pr["id"].as_str().unwrap(), i + 1));
                    let cap = if captions.len() > 1 {
                        captions.get(i).cloned().unwrap_or_default()
                    } else {
                        captions.first().cloned().unwrap_or_default()
                    };
                    std::fs::write(
                        &page,
                        compose_html(w, h, &data_uri(img), &cap, None, pr["banner"] == true),
                    )
                    .map_err(|e| e.to_string())?;
                    shoot(&file_url(&page), &out, w, h, 500)?;
                    made.push(json!({"store": st, "preset": pr["id"], "w": w, "h": h, "file": out.to_string_lossy()}));
                }
            }
        }
        Ok(())
    })();
    let _ = std::fs::remove_dir_all(&tmp);
    res.map(|_| made)
}
/// Pictograme la toate dimensiunile. Fără sursă: pictograma generică PECETE (de înlocuit!). Apple cere pictograma fără transparență.
pub fn make_icons(
    src: Option<&Path>,
    out_dir: &Path,
    stores: &[String],
) -> Result<(Vec<Value>, bool), String> {
    std::fs::create_dir_all(out_dir).map_err(|e| e.to_string())?;
    let tmp = tmpdir("ico");
    let mut made = vec![];
    let have = src.map(|s| s.exists()).unwrap_or(false);
    let img = if have {
        data_uri(src.unwrap())
    } else {
        format!("data:image/png;base64,{}", b64(&icon_png(512, false)))
    };
    let res = (|| -> Result<(), String> {
        for st in stores {
            for &n in icon_sizes(st) {
                let page = tmp.join(format!("i{st}{n}.html"));
                let out = out_dir.join(format!("{st}-{n}.png"));
                std::fs::write(&page, format!("<!doctype html><meta charset=\"utf-8\"><style>html,body{{margin:0;width:{n}px;height:{n}px;overflow:hidden;background:{}}}img{{width:{n}px;height:{n}px;display:block}}</style><img src=\"{img}\">", if st == "appstore" { "#ffffff" } else { "transparent" })).map_err(|e| e.to_string())?;
                shoot(&file_url(&page), &out, n, n, 300)?;
                made.push(json!({"store": st, "size": n, "file": out.to_string_lossy()}));
            }
        }
        Ok(())
    })();
    let _ = std::fs::remove_dir_all(&tmp);
    res.map(|_| (made, !have))
}
