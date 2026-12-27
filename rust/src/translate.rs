// SPDX-License-Identifier: Apache-2.0
//! Traduceri pentru listările din magazine, cu motoare LOCALE sau auto-găzduite (LibreTranslate, Ollama, comandă locală).
//! Protejează adrese, cod și termeni din glosar, respectă limitele de caractere, ține o memorie de traducere.
//! Tot ce iese este marcat „de revizuit": traducerea automată trebuie citită de un om înainte de publicare.
use crate::net;
use crate::quality::rxj;
use crate::util::*;
use serde_json::{Map, Value, json};
use sha1::{Digest, Sha1};
use std::path::{Path, PathBuf};

pub fn langs() -> Value {
    let l = |code: &str, name: &str, play: Option<&str>, apple: Option<&str>, minority: bool| {
        let mut v = json!({"code": code, "name": name, "play": play, "apple": apple});
        if minority {
            v["minorityRO"] = json!(true);
        }
        v
    };
    json!([
        l("ro", "română", Some("ro"), Some("ro"), false),
        l("en", "engleză", Some("en-US"), Some("en-US"), false),
        l("hu", "maghiară", Some("hu-HU"), Some("hu"), true),
        l("de", "germană", Some("de-DE"), Some("de-DE"), true),
        l("uk", "ucraineană", Some("uk"), Some("uk"), true),
        l("sr", "sârbă", Some("sr"), None, true),
        l("hr", "croată", Some("hr"), Some("hr"), true),
        l("bg", "bulgară", Some("bg"), Some("bg"), true),
        l("tr", "turcă", Some("tr-TR"), Some("tr"), true),
        l("ru", "rusă", Some("ru-RU"), Some("ru"), true),
        l("sk", "slovacă", Some("sk"), Some("sk"), true),
        l("cs", "cehă", Some("cs-CZ"), Some("cs"), true),
        l("pl", "poloneză", Some("pl-PL"), Some("pl"), true),
        l("el", "greacă", Some("el-GR"), Some("el"), true),
        l("it", "italiană", Some("it-IT"), Some("it"), true),
        l("sq", "albaneză", Some("sq"), None, true),
        l("mk", "macedoneană", Some("mk-MK"), None, true),
        l("hy", "armeană", Some("hy-AM"), None, true),
        l("fr", "franceză", Some("fr-FR"), Some("fr-FR"), false),
        l("es", "spaniolă", Some("es-ES"), Some("es-ES"), false),
        l("pt", "portugheză", Some("pt-PT"), Some("pt-PT"), false),
        l("nl", "neerlandeză", Some("nl-NL"), Some("nl-NL"), false),
        l("sv", "suedeză", Some("sv-SE"), Some("sv"), false),
        l("rom", "romani", None, None, true),
        l("yi", "idiș", None, None, true),
        l("tt", "tătară", None, None, true)
    ])
}
pub fn known_lang(code: &str) -> bool {
    langs()
        .as_array()
        .unwrap()
        .iter()
        .any(|x| x["code"] == code)
}
fn sha(s: &str) -> String {
    let mut h = Sha1::new();
    h.update(s.as_bytes());
    h.finalize().iter().map(|b| format!("{b:02x}")).collect()
}

pub type Engine = Box<dyn Fn(&str, &str, &str) -> Result<String, String>>;
fn local_host(h: &str) -> bool {
    rxj(
        r"^(127\.|localhost$|\[::1\]|10\.|192\.168\.|172\.(1[6-9]|2\d|3[01])\.)",
        false,
    )
    .is_match(h)
    .unwrap_or(false)
}
fn run_cmd(bin: &str, args: &[String], input: &str) -> Result<String, String> {
    let r = crate::gui::run(bin, args, Some(input), 60);
    if r.code == 0 {
        Ok(r.out.trim().to_string())
    } else {
        Err(format!(
            "{bin}: {}",
            r.err.chars().take(120).collect::<String>()
        ))
    }
}
/// cfg: {backend:'libretranslate'|'ollama'|'command', url, apiKey, model, cmd, args, allowRemote}
pub fn make_engine(cfg: &Value) -> Result<Engine, String> {
    let backend = cfg["backend"].as_str().unwrap_or("");
    if backend.is_empty() {
        return Err("Alege un motor de traducere în Siguranță/Unelte.".into());
    }
    let url = cfg["url"].as_str().unwrap_or("");
    if !url.is_empty() {
        let h = net::host_of(url).ok_or("Adresă invalidă")?;
        if !local_host(&h) && cfg["allowRemote"] != true {
            return Err("Motorul este pe un server public: textul tău ar pleca pe internet. Bifează „permit server extern” dacă accepți asta.".into());
        }
    }
    let base = url.trim_end_matches('/').to_string();
    match backend {
        "libretranslate" => {
            let key = cfg["apiKey"].as_str().unwrap_or("").to_string();
            Ok(Box::new(move |text, from, to| {
                let mut b = json!({"q": text, "source": from, "target": to, "format": "text"});
                if !key.is_empty() {
                    b["api_key"] = json!(key);
                }
                let r = net::post_json(&format!("{base}/translate"), &b, &[], 60)?;
                if !(200..300).contains(&r.status) {
                    return Err(format!(
                        "motor de traducere: HTTP {} {}",
                        r.status,
                        r.text.chars().take(120).collect::<String>()
                    ));
                }
                serde_json::from_str::<Value>(&r.text).map_err(|e| e.to_string())?["translatedText"]
                    .as_str()
                    .map(String::from)
                    .ok_or_else(|| "răspuns fără translatedText".to_string())
            }))
        }
        "ollama" => {
            let model = cfg["model"]
                .as_str()
                .filter(|s| !s.is_empty())
                .unwrap_or("llama3")
                .to_string();
            Ok(Box::new(move |text, from, to| {
                let b = json!({"model": model, "stream": false, "prompt": format!("Translate the following text from {from} to {to}. Keep tokens like __P0__ unchanged. Output only the translation.\n\n{text}")});
                let r = net::post_json(&format!("{base}/api/generate"), &b, &[], 120)?;
                if !(200..300).contains(&r.status) {
                    return Err(format!(
                        "motor de traducere: HTTP {} {}",
                        r.status,
                        r.text.chars().take(120).collect::<String>()
                    ));
                }
                serde_json::from_str::<Value>(&r.text).map_err(|e| e.to_string())?["response"]
                    .as_str()
                    .map(|s| s.trim().to_string())
                    .ok_or_else(|| "răspuns fără response".to_string())
            }))
        }
        "command" => {
            let cmd = cfg["cmd"].as_str().unwrap_or("").to_string();
            if cmd.is_empty() || cmd.chars().any(|c| ";&|`$<>\n".contains(c)) {
                return Err("Comandă locală invalidă.".into());
            }
            let args: Vec<String> = cfg["args"]
                .as_array()
                .map(|a| {
                    a.iter()
                        .map(|x| {
                            x.as_str()
                                .map(String::from)
                                .unwrap_or_else(|| x.to_string())
                        })
                        .collect()
                })
                .unwrap_or_default();
            Ok(Box::new(move |text, from, to| {
                run_cmd(
                    &cmd,
                    &args
                        .iter()
                        .map(|a| a.replace("{from}", from).replace("{to}", to))
                        .collect::<Vec<_>>(),
                    text,
                )
            }))
        }
        o => Err(format!("Motor necunoscut: {o}")),
    }
}

pub fn protect(text: &str, glossary: &[String]) -> (String, Vec<String>) {
    let mut keep: Vec<String> = vec![];
    let re = rxj(
        r"`[^`\n]+`|https?://\S+|\{\{[^}]+\}\}|%[sd]|\{[0-9a-z_]+\}",
        true,
    );
    let mut t = String::new();
    let mut last = 0;
    for mt in re.find_iter(text).flatten() {
        t.push_str(&text[last..mt.start()]);
        keep.push(mt.as_str().to_string());
        t.push_str(&format!("__P{}__", keep.len() - 1));
        last = mt.end();
    }
    t.push_str(&text[last..]);
    for g in glossary {
        if g.is_empty() {
            continue;
        }
        let re = rxj(&format!(r"\b{}\b", fancy_regex::escape(g)), false);
        let mut out = String::new();
        let mut last = 0;
        for mt in re.find_iter(&t).flatten() {
            out.push_str(&t[last..mt.start()]);
            keep.push(mt.as_str().to_string());
            out.push_str(&format!("__P{}__", keep.len() - 1));
            last = mt.end();
        }
        out.push_str(&t[last..]);
        t = out;
    }
    (t, keep)
}
pub fn restore(t: &str, keep: &[String]) -> (String, bool) {
    let re = rxj(r"__P(\d+)__", false);
    let mut out = String::new();
    let mut last = 0;
    for c in re.captures_iter(t).flatten() {
        let m0 = c.get(0).unwrap();
        out.push_str(&t[last..m0.start()]);
        match c[1].parse::<usize>().ok().and_then(|i| keep.get(i)) {
            Some(k) => out.push_str(k),
            None => out.push_str(m0.as_str()),
        }
        last = m0.end();
    }
    out.push_str(&t[last..]);
    (
        out,
        (0..keep.len()).all(|i| t.contains(&format!("__P{i}__"))),
    )
}
fn cut(s: &str, max: usize) -> String {
    let c: Vec<char> = s.chars().collect();
    if c.len() <= max {
        return s.to_string();
    }
    let h: String = c[..max - 1].iter().collect();
    format!("{}…", rxj(r"\s+\S*$", false).replace(&h, ""))
}

pub struct Memory {
    path: PathBuf,
    d: Map<String, Value>,
}
impl Memory {
    pub fn open(path: &Path) -> Memory {
        let d = std::fs::read_to_string(path)
            .ok()
            .and_then(|s| serde_json::from_str::<Value>(&s).ok())
            .and_then(|v| v.as_object().cloned())
            .unwrap_or_default();
        Memory {
            path: path.to_path_buf(),
            d,
        }
    }
    pub fn get(&self, k: &str) -> Option<&str> {
        self.d.get(k).and_then(|v| v.as_str())
    }
    pub fn set(&mut self, k: &str, v: &str) {
        self.d.insert(k.to_string(), json!(v));
    }
    pub fn save(&self) {
        if let Some(p) = self.path.parent() {
            let _ = std::fs::create_dir_all(p);
        }
        let _ = std::fs::write(&self.path, Value::Object(self.d.clone()).to_string());
    }
}
pub fn translate_text(
    engine: &Engine,
    text: &str,
    from: &str,
    to: &str,
    glossary: &[String],
    max: usize,
    mut memory: Option<&mut Memory>,
    engine_id: &str,
) -> Result<(String, Vec<String>), String> {
    let (mut flags, mut out) = (vec![], vec![]);
    for para in rxj(r"\n{2,}", false).split(text).flatten() {
        if para.trim().is_empty() {
            continue;
        }
        let key = sha(&[engine_id, from, to, para, &glossary.join(",")].join("|"));
        if let Some(v) = memory.as_ref().and_then(|m| m.get(&key)) {
            out.push(v.to_string());
            continue;
        }
        let (t, keep) = protect(para, glossary);
        let tr = engine(&t, from, to)?;
        let (txt, ok) = restore(&tr, &keep);
        if !ok || txt.trim().is_empty() {
            flags.push("element protejat pierdut: paragraf lăsat în limba sursă".to_string());
            out.push(para.to_string());
            continue;
        }
        if let Some(m) = memory.as_deref_mut() {
            m.set(&key, &txt);
        }
        out.push(txt);
    }
    let mut res = out.join("\n\n");
    if res.chars().count() > max {
        res = cut(&res, max);
        flags.push(format!("tăiat la {max} de caractere"));
    }
    Ok((res, flags))
}
/// listing: {title, short, full}; limits: {name, short, full}. Returnează {lang: {flags, title, short, full}}.
pub fn translate_listing(
    engine: &Engine,
    listing: &Value,
    from: &str,
    target: &[String],
    limits: &Value,
    glossary: &[String],
    memory: &mut Memory,
    engine_id: &str,
    mut on_progress: impl FnMut(&str, &Value),
) -> Result<Value, String> {
    let mut res = Map::new();
    let title = listing["title"].as_str().unwrap_or("").to_string();
    for lang in target {
        let mut o = json!({"flags": []});
        let mut fl: Vec<Value> = vec![];
        for (k, max) in [
            ("title", limits["name"].as_u64()),
            ("short", limits["short"].as_u64()),
            ("full", limits["full"].as_u64()),
        ] {
            let mut g = vec![title.clone()];
            g.extend_from_slice(glossary);
            let (t, f) = translate_text(
                engine,
                listing[k].as_str().unwrap_or(""),
                from,
                lang,
                &g,
                max.unwrap_or(u64::MAX) as usize,
                Some(memory),
                engine_id,
            )?;
            o[k] = json!(if k == "title" {
                rxj(r"\n+", false).replace_all(&t, " ").to_string()
            } else {
                t
            });
            fl.extend(f.into_iter().map(|x| json!(format!("{k}: {x}"))));
        }
        o["flags"] = json!(fl);
        on_progress(lang, &o);
        res.insert(lang.clone(), o);
    }
    memory.save();
    Ok(Value::Object(res))
}
/// Scrie rezultatul în structurile cerute de magazine și de fastlane/F-Droid.
pub fn write_listings(dir: &Path, res: &Value, from: &str) -> R<Value> {
    std::fs::create_dir_all(dir)?;
    let table = langs();
    let (mut review, mut skipped) = (vec![], vec![]);
    let w = |p: PathBuf, t: &str| -> R<()> {
        if let Some(d) = p.parent() {
            std::fs::create_dir_all(d)?;
        }
        std::fs::write(p, format!("{}\n", t.trim()))?;
        Ok(())
    };
    let obj = res.as_object().cloned().unwrap_or_default();
    for (code, o) in &obj {
        let l = table
            .as_array()
            .unwrap()
            .iter()
            .find(|x| x["code"] == code.as_str())
            .cloned()
            .unwrap_or(json!({"code": code, "play": code, "apple": null}));
        let (title, short, full) = (
            o["title"].as_str().unwrap_or(""),
            o["short"].as_str().unwrap_or(""),
            o["full"].as_str().unwrap_or(""),
        );
        if let Some(p) = l["play"].as_str() {
            let d = dir.join("fastlane/metadata/android").join(p);
            w(d.join("title.txt"), title)?;
            w(d.join("short_description.txt"), short)?;
            w(d.join("full_description.txt"), full)?;
        }
        if let Some(a) = l["apple"].as_str() {
            let d = dir.join("fastlane/metadata").join(a);
            w(d.join("name.txt"), title)?;
            w(
                d.join("subtitle.txt"),
                &short.chars().take(30).collect::<String>(),
            )?;
            w(
                d.join("promotional_text.txt"),
                &short.chars().take(170).collect::<String>(),
            )?;
            w(d.join("description.txt"), full)?;
        }
        w(
            dir.join("altele").join(format!("{code}.md")),
            &format!("# {title}\n\n{short}\n\n{full}"),
        )?;
        if l["play"].is_null() && l["apple"].is_null() {
            skipped.push(code.clone());
        }
        let fl: Vec<&str> = o["flags"]
            .as_array()
            .map(|a| a.iter().filter_map(|x| x.as_str()).collect())
            .unwrap_or_default();
        review.push(format!(
            "- {code}{}",
            if fl.is_empty() {
                String::new()
            } else {
                format!(": {}", fl.join("; "))
            }
        ));
    }
    std::fs::write(
        dir.join("REVIZUIRE.md"),
        format!(
            "# De revizuit înainte de publicare\n\nToate textele sunt traduse automat din „{from}”. Citește-le sau pune pe cineva care vorbește limba să le citească: o traducere greșită într-o listare se vede public.\n\n{}\n{}",
            review.join("\n"),
            if skipped.is_empty() {
                String::new()
            } else {
                format!(
                    "\nLimbi pe care magazinele nu le oferă (rămân în folderul „altele”, pentru aplicație și site): {}\n",
                    skipped.join(", ")
                )
            }
        ),
    )?;
    Ok(json!({"dir": dir.to_string_lossy(), "count": obj.len(), "skipped": skipped}))
}
