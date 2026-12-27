// SPDX-License-Identifier: Apache-2.0
//! Calitate și depunere: conformitatea textelor (compliance), accesibilitate (a11y), politica de confidențialitate,
//! asistentul de completare, kitul de depunere, pagina de descărcări și memoria build-ului incremental.
//! Port al modulelor Node cu același nume; expresiile regulate urmează semantica JavaScript (\b și \w doar ASCII).
use crate::util::*;
use fancy_regex::Regex;
use serde_json::{Map, Value, json};

/// Compilează un șablon scris pentru JavaScript: \b și \w rămân ASCII, ca în JS fără indicatorul u.
pub fn rxj(p: &str, ci: bool) -> Regex {
    let mut s = String::new();
    let b: Vec<char> = p.chars().collect();
    let mut i = 0;
    let mut in_class = false;
    while i < b.len() {
        let c = b[i];
        if c == '\\' && i + 1 < b.len() {
            let n = b[i + 1];
            match (n, in_class) {
                ('b', false) => s.push_str(
                    "(?:(?<=[A-Za-z0-9_])(?![A-Za-z0-9_])|(?<![A-Za-z0-9_])(?=[A-Za-z0-9_]))",
                ),
                ('w', false) => s.push_str("[A-Za-z0-9_]"),
                ('w', true) => s.push_str("A-Za-z0-9_"),
                _ => {
                    s.push(c);
                    s.push(n);
                }
            }
            i += 2;
            continue;
        }
        if c == '[' {
            in_class = true;
        } else if c == ']' {
            in_class = false;
        }
        s.push(c);
        i += 1;
    }
    Regex::new(&format!("{}{}", if ci { "(?i)" } else { "" }, s))
        .unwrap_or_else(|e| panic!("regex intern invalid {p}: {e}"))
}
fn m(re: &Regex, s: &str) -> bool {
    re.is_match(s).unwrap_or(false)
}
fn first<'a>(re: &Regex, s: &'a str) -> Option<&'a str> {
    re.find(s).ok().flatten().map(|x| x.as_str())
}
fn esc(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
        .replace('\'', "&#39;")
}
fn esc3(s: &str) -> String {
    s.replace('&', "&amp;")
        .replace('<', "&lt;")
        .replace('>', "&gt;")
        .replace('"', "&quot;")
}
fn sv(v: &Value) -> &str {
    v.as_str().unwrap_or("")
}
fn chars(s: &str, n: usize) -> String {
    s.chars().take(n).collect()
}

/* ============================ compliance ============================ */
struct Rule {
    id: &'static str,
    sev: &'static str,
    re: Regex,
    why: &'static str,
    suggest: &'static str,
    stores: &'static [&'static str],
}
fn rules() -> Vec<Rule> {
    let r = |id, sev, p: &str, why, suggest, stores| Rule {
        id,
        sev,
        re: rxj(p, true),
        why,
        suggest,
        stores,
    };
    vec![
        r(
            "medical",
            "blocant",
            r"\b(vindec\w*|trateaz\w*|tratament\w*|cur[ăa] (boli|boala)|diagnostic\w*|elimin[ăa] (durerea|boala)|\bcures?\b|\bheals?\b|\btreats?\b|\bdiagnos\w+|\bcure[sd]?\b)",
            "Afirmații medicale (vindecare, tratament, diagnostic) cer dovezi și, adesea, statut de dispozitiv medical. Google și Apple le resping frecvent.",
            "Scrie „informații educative despre …; nu înlocuiește sfatul medicului”.",
            &["play", "appstore", "msstore", "galaxy", "huawei"],
        ),
        r(
            "guarantee",
            "important",
            r"\b(garant\w*|100 ?%|sigur (func[țt]ioneaz[ăa]|rezultate)|guarantee[sd]?|risk[- ]free|fără riscuri)\b",
            "Garanții și procente absolute sunt considerate înșelătoare.",
            "Descrie ce face aplicația, fără promisiuni de rezultat.",
            &[],
        ),
        r(
            "prediction",
            "important",
            r"\b(prezice\w*|prevede\w* viitorul|îți (spune|arat[ăa]) viitorul|predict\w* (your )?future|fortune|ghicit\w*)\b",
            "Aplicațiile de ghicit/prezis sunt acceptate de obicei doar ca divertisment, cu mențiune clară.",
            "Adaugă: „Aplicație de divertisment și cultură generală; nu oferă predicții reale.”",
            &[],
        ),
        r(
            "superlative",
            "minor",
            r"\b(cel mai bun\w*|nr\.? ?1|#1|number ?one|best (app|in)|№ ?1)\b",
            "Superlativele nedovedite și „#1” încalcă regulile de metadate (Apple 2.3, Google Metadata policy).",
            "Înlocuiește cu o descriere factuală.",
            &[],
        ),
        r(
            "store-names",
            "important",
            r"\b(google play|app ?store|apple|microsoft store|samsung|android|iphone|windows)\b",
            "Numele altor platforme în titlu/cuvinte-cheie sunt interzise ca „spam de metadate” sau sugerează afiliere. În descriere sunt tolerate doar pentru compatibilitate.",
            "Scoate-le din titlu și din cuvinte-cheie.",
            &["title"],
        ),
        r(
            "official",
            "important",
            r"\b(oficial\w*|official|aprobat de|endorsed by|autorizat de|guvern\w*|ministerul)\b",
            "Sugerarea unei afilieri oficiale poate fi luată drept uzurpare de identitate.",
            "Scrie explicit că aplicația este independentă.",
            &[],
        ),
        r(
            "price",
            "minor",
            r"\b(gratis|gratuit\w*|free|ofert[ăa]|reducere|sale|discount)\b",
            "Prețul și promoțiile nu au ce căuta în titlu sau descrierea scurtă (Google Play).",
            "Mută informația în descrierea lungă, dacă e cazul.",
            &["title", "short"],
        ),
        r(
            "child",
            "important",
            r"\b(copii|copil\w*|kids|children|minori)\b",
            "Dacă te adresezi copiilor intri sub reguli speciale (COPPA, Familii la Google, Kids Category).",
            "Declară corect publicul țintă; evită cuvântul dacă aplicația nu e pentru copii.",
            &[],
        ),
        r(
            "finance",
            "important",
            r"\b(câștig\w+ bani|castig\w+ bani|profit garantat|investi\w+|crypto|criptomonede|trading|earn money)\b",
            "Conținutul financiar cere declarații și licențe în mai multe țări.",
            "Adaugă mențiunea că nu este sfat financiar.",
            &[],
        ),
        r(
            "trademark",
            "blocant",
            r"\b(wd-?40|lotus|pointofix|scantailor|moho|brilliant|screenrec|browsershots|ccleaner|xenu|libreoffice|photoshop|whatsapp|facebook|instagram|youtube|netflix|tiktok|ibm)\b",
            "Mărci ale altora în titlu sau descriere pot duce la respingere pentru încălcarea mărcilor.",
            "Folosește numele tău propriu; poți menționa „alternativă la …” doar în descrierea lungă, dacă magazinul o permite.",
            &[],
        ),
    ]
}
struct Topic {
    id: &'static str,
    re: Regex,
    ro: &'static str,
    en: &'static str,
}
fn topics() -> Vec<Topic> {
    let t = |id, p: &str, ro, en| Topic {
        id,
        re: rxj(p, true),
        ro,
        en,
    };
    vec![
        t(
            "divinatie",
            r"\b(chiroman\w*|palmistry|bobi|descânt\w*|radiestezi\w*|dowsing|astrolog\w*|horoscop\w*|tarot|divina\w*)\b",
            "Aplicație de divertisment și cultură generală. Conținutul nu constituie sfat medical, financiar sau juridic și nu oferă predicții verificabile.",
            "Entertainment and general-culture app. Content is not medical, financial or legal advice and offers no verifiable predictions.",
        ),
        t(
            "sanatate",
            r"\b(acupunctur\w*|acupresiun\w*|diet\w*|nutri[țt]i\w*|aliment\w*|sănătate|health|medic\w*|terapi\w*)\b",
            "Informații cu caracter educativ. Nu înlocuiesc consultul unui medic sau al altui specialist.",
            "Educational information only. It does not replace advice from a doctor or other professional.",
        ),
        t(
            "energie",
            r"\b(inforenergetic\w*|bioenerg\w*|aur[ăa]|reiki|cakr\w*)\b",
            "Conținut cultural și de dezvoltare personală, fără pretenție de eficacitate medicală dovedită.",
            "Cultural and personal-development content, with no claim of proven medical efficacy.",
        ),
        t(
            "psiho",
            r"\b(iq|eq|cq|test de personalitate|coeficient de inteligen\w*|quotient)\b",
            "Rezultatele au caracter orientativ și de divertisment; nu reprezintă o evaluare psihologică profesională.",
            "Results are indicative and for entertainment; they are not a professional psychological assessment.",
        ),
    ]
}
const FIELDS: [&str; 3] = ["title", "short", "full"];
/// `text`: {title, short, full, extra?} sau un șir.
pub fn scan_text(text: &Value) -> Value {
    let t: Value = if let Some(s) = text.as_str() {
        json!({"full": s})
    } else if text.is_object() {
        text.clone()
    } else {
        json!({})
    };
    let all = format!(
        "{}\n{}",
        FIELDS
            .iter()
            .map(|f| sv(&t[*f]))
            .collect::<Vec<_>>()
            .join("\n"),
        sv(&t["extra"])
    );
    let mut out: Vec<Value> = vec![];
    for r in rules() {
        for f in FIELDS {
            let v = sv(&t[f]);
            if v.is_empty() {
                continue;
            }
            if r.stores.iter().any(|s| FIELDS.contains(s)) && !r.stores.contains(&f) {
                continue;
            }
            if let Some(mt) = first(&r.re, v) {
                out.push(json!({"id": r.id, "sev": r.sev, "field": f, "match": mt, "why": r.why, "suggest": r.suggest, "stores": r.stores.iter().filter(|s| !FIELDS.contains(s)).collect::<Vec<_>>()}));
            }
        }
    }
    let wre = rxj(r"[a-zăâîșț]{4,}", false);
    let low = sv(&t["short"]).to_lowercase();
    let mut cnt: Vec<(String, u32)> = vec![];
    for w in wre.find_iter(&low).flatten() {
        let w = w.as_str().to_string();
        match cnt.iter_mut().find(|x| x.0 == w) {
            Some(x) => x.1 += 1,
            None => cnt.push((w, 1)),
        }
    }
    if let Some((w, _)) = cnt.iter().find(|x| x.1 >= 3) {
        out.push(json!({"id": "stuffing", "sev": "important", "field": "short", "match": w, "why": "Cuvânt repetat de prea multe ori în descrierea scurtă: „keyword stuffing”.", "suggest": "Reformulează natural.", "stores": []}));
    }
    let title = sv(&t["title"]);
    let caps = title
        .chars()
        .filter(|c| "ABCDEFGHIJKLMNOPQRSTUVWXYZĂÂÎȘȚ".contains(*c))
        .count();
    let letters = title
        .chars()
        .filter(|c| c.is_ascii_alphabetic() || "ĂÂÎȘȚăâîșț".contains(*c))
        .count();
    if letters >= 8 && (caps as f64) / (letters as f64) > 0.7 {
        out.push(json!({"id": "allcaps", "sev": "minor", "field": "title", "match": title, "why": "Titlu scris numai cu majuscule.", "suggest": "Folosește majuscule normale.", "stores": []}));
    }
    if title
        .chars()
        .any(|c| matches!(c as u32, 0x1F300..=0x1FAFF | 0x2600..=0x27BF))
    {
        out.push(json!({"id": "emoji", "sev": "minor", "field": "title", "match": "(emoji)", "why": "Emoji în titlu sunt respinse de Google Play.", "suggest": "Scoate-le.", "stores": ["play"]}));
    }
    let tp: Vec<Topic> = topics().into_iter().filter(|x| m(&x.re, &all)).collect();
    let has_disc = m(
        &rxj(
            r"(nu (înlocuie[sș]te|constituie|ofer[ăa])|not (a substitute|medical|financial)|divertisment|entertainment|educativ|educational)",
            true,
        ),
        &all,
    );
    let disclaimers: Vec<Value> = tp
        .iter()
        .map(|x| json!({"topic": x.id, "ro": x.ro, "en": x.en, "present": has_disc}))
        .collect();
    if disclaimers.iter().any(|d| d["present"] == false) {
        out.push(json!({"id": "disclaimer", "sev": "important", "field": "full", "match": tp.iter().map(|x| x.id).collect::<Vec<_>>().join(", "), "why": "Subiect sensibil fără mențiune de tipul „divertisment / nu înlocuiește sfatul unui specialist”.", "suggest": disclaimers.iter().map(|d| sv(&d["ro"])).collect::<Vec<_>>().join(" "), "stores": []}));
    }
    let pen: i64 = out
        .iter()
        .map(|f| match sv(&f["sev"]) {
            "blocant" => 25,
            "important" => 10,
            "minor" => 3,
            _ => 0,
        })
        .sum();
    json!({"findings": out, "topics": tp.iter().map(|x| x.id).collect::<Vec<_>>(), "disclaimers": disclaimers, "score": (100 - pen).max(0)})
}

/* ============================ a11y ============================ */
fn tags(html: &str, name: &str) -> Vec<(String, usize)> {
    let re = rxj(&format!(r"<{name}\b([^>]*)>"), true);
    re.captures_iter(html)
        .flatten()
        .map(|c| {
            (
                c.get(1).map(|x| x.as_str()).unwrap_or("").to_string(),
                c.get(0).unwrap().start(),
            )
        })
        .collect()
}
fn attr(a: &str, n: &str) -> Option<String> {
    let re = rxj(
        &format!(r#"(?:^|\s){n}\s*=\s*("([^"]*)"|'([^']*)'|([^\s>]+))"#),
        true,
    );
    re.captures(a).ok().flatten().map(|c| {
        c.get(2)
            .or(c.get(3))
            .or(c.get(4))
            .map(|x| x.as_str())
            .unwrap_or("")
            .to_string()
    })
}
fn has_attr(a: &str, n: &str) -> bool {
    m(&rxj(&format!(r"(?:^|\s){n}(?:\s*=|\s|$)"), true), a)
}
fn lum(h: &str) -> Option<f64> {
    let mut h = h.trim_start_matches('#').to_string();
    if h.is_empty() || !h.chars().all(|c| c.is_ascii_hexdigit()) {
        return None;
    }
    if h.len() == 3 {
        h = h.chars().flat_map(|c| [c, c]).collect();
    }
    if h.len() != 6 {
        return None;
    }
    let v: Vec<f64> = (0..3)
        .map(|i| {
            let c = u8::from_str_radix(&h[i * 2..i * 2 + 2], 16).unwrap() as f64 / 255.0;
            if c <= 0.03928 {
                c / 12.92
            } else {
                ((c + 0.055) / 1.055).powf(2.4)
            }
        })
        .collect();
    Some(0.2126 * v[0] + 0.7152 * v[1] + 0.0722 * v[2])
}
pub fn contrast(a: &str, b: &str) -> Option<f64> {
    let (x, y) = (lum(a)?, lum(b)?);
    let (hi, lo) = if x > y { (x, y) } else { (y, x) };
    Some((hi + 0.05) / (lo + 0.05))
}
pub fn audit_html(html: &str) -> Value {
    let mut f: Vec<Value> = vec![];
    let mut add = |id: &str, sev: &str, msg: String, n: usize| {
        f.push(json!({"id": id, "sev": sev, "msg": msg, "count": n}))
    };
    let no = rxj(r"<script[\s\S]*?</script>", true)
        .replace_all(html, "")
        .to_string();
    let no = Regex::new(r"<!--[\s\S]*?-->")
        .unwrap()
        .replace_all(&no, "")
        .to_string();
    let no = no.as_str();
    let root = rxj(r"<html\b([^>]*)>", true).captures(no).ok().flatten();
    if root
        .as_ref()
        .map(|c| attr(c.get(1).map(|x| x.as_str()).unwrap_or(""), "lang").is_none())
        .unwrap_or(true)
    {
        add(
            "lang",
            "important",
            "Elementul <html> nu are atributul lang; cititoarele de ecran aleg greșit vocea."
                .into(),
            1,
        );
    }
    if !m(&rxj(r"<title[^>]*>\s*\S", true), no) {
        add("title", "important", "Pagina nu are <title>.".into(), 1);
    }
    match tags(no, "meta")
        .into_iter()
        .find(|t| m(&rxj(r#"name\s*=\s*["']?viewport"#, true), &t.0))
    {
        None => add(
            "viewport",
            "important",
            "Lipsește meta viewport; pagina nu se adaptează pe telefon.".into(),
            1,
        ),
        Some(v) => {
            if m(
                &rxj(
                    r"user-scalable\s*=\s*(no|0)|maximum-scale\s*=\s*1(\.0)?\b",
                    true,
                ),
                &v.0,
            ) {
                add(
                    "zoom",
                    "important",
                    "Viewport blochează mărirea (user-scalable=no / maximum-scale=1).".into(),
                    1,
                )
            }
        }
    }
    let imgs = tags(no, "img")
        .into_iter()
        .filter(|t| !has_attr(&t.0, "alt"))
        .count();
    if imgs > 0 {
        add(
            "img-alt",
            "important",
            "Imagini fără atributul alt.".into(),
            imgs,
        );
    }
    let label_for: Vec<String> = rxj(r#"<label\b[^>]*\bfor\s*=\s*["']?([^"'\s>]+)"#, true)
        .captures_iter(no)
        .flatten()
        .map(|c| c[1].to_string())
        .collect();
    let in_label = rxj(r"<label\b[^>]*>(?:(?!</label>)[\s\S])*$", true);
    let mut bad = 0;
    let mut fields = tags(no, "input");
    fields.extend(tags(no, "select"));
    fields.extend(tags(no, "textarea"));
    for (a, idx) in fields {
        let ty = attr(&a, "type")
            .unwrap_or_else(|| "text".into())
            .to_lowercase();
        if ["hidden", "submit", "button", "reset", "image"].contains(&ty.as_str()) {
            continue;
        }
        let id = attr(&a, "id");
        let mut from = idx.saturating_sub(200);
        while !no.is_char_boundary(from) {
            from += 1;
        }
        let before = &no[from..idx];
        if !(has_attr(&a, "aria-label")
            || has_attr(&a, "aria-labelledby")
            || has_attr(&a, "title")
            || id.as_ref().map(|i| label_for.contains(i)).unwrap_or(false)
            || m(&in_label, before))
        {
            bad += 1;
        }
    }
    if bad > 0 {
        add("field-label", "important", "Câmpuri de formular fără etichetă (label, aria-label sau title). Placeholder-ul singur nu este etichetă.".into(), bad);
    }
    let tagre = rxj(r"<[^>]*>", false);
    let unnamed = rxj(r"<(button|a)\b([^>]*)>([\s\S]*?)</\1>", true)
        .captures_iter(no)
        .flatten()
        .filter(|c| {
            let inner = tagre.replace_all(&c[3], "").trim().to_string();
            let img_alt = m(&rxj(r#"<img\b[^>]*\balt\s*=\s*["'][^"']+"#, true), &c[3]);
            inner.is_empty()
                && !img_alt
                && !has_attr(&c[2], "aria-label")
                && !has_attr(&c[2], "aria-labelledby")
                && !has_attr(&c[2], "title")
        })
        .count();
    if unnamed > 0 {
        add(
            "name",
            "important",
            "Butoane sau legături fără text accesibil.".into(),
            unnamed,
        );
    }
    let clicky = rxj(r"<(div|span|li|td|p)\b([^>]*\bonclick\b[^>]*)>", true)
        .captures_iter(no)
        .flatten()
        .filter(|c| !m(&rxj(r"role\s*=", true), &c[2]) || !m(&rxj("tabindex", true), &c[2]))
        .count();
    if clicky > 0 {
        add("click-div", "important", "Elemente care reacționează la clic, dar nu sunt butoane (fără role și tabindex): nu se pot folosi de la tastatură.".into(), clicky);
    }
    let tab = rxj(r#"tabindex\s*=\s*["']?[1-9]\d*"#, true)
        .find_iter(no)
        .flatten()
        .count();
    if tab > 0 {
        add(
            "tabindex",
            "minor",
            "tabindex pozitiv schimbă ordinea firească de navigare.".into(),
            tab,
        );
    }
    let css: String = rxj(r"<style[^>]*>([\s\S]*?)</style>", true)
        .captures_iter(no)
        .flatten()
        .map(|c| c[1].to_string())
        .collect::<Vec<_>>()
        .join("\n");
    if m(&rxj(r"outline\s*:\s*(none|0)\b", true), &css)
        && !m(
            &rxj(
                r":focus-visible|:focus\s*\{[^}]*(box-shadow|border|background)",
                true,
            ),
            &css,
        )
    {
        add(
            "focus",
            "important",
            "Conturul de focalizare este eliminat fără o alternativă vizibilă.".into(),
            1,
        );
    }
    if m(&rxj(r"(animation|transition)\s*:", true), &css)
        && !m(&rxj("prefers-reduced-motion", true), &css)
    {
        add(
            "motion",
            "minor",
            "Animații fără suport pentru prefers-reduced-motion.".into(),
            1,
        );
    }
    let (mut low, mut worst) = (0usize, 99.0f64);
    let colre = rxj(r"(?:^|;)\s*color\s*:\s*(#[0-9a-f]{3,6})\b", true);
    let bgre = rxj(
        r"(?:^|;)\s*background(?:-color)?\s*:\s*(#[0-9a-f]{3,6})\b",
        true,
    );
    for c in rxj(r"\{([^{}]*)\}", false)
        .captures_iter(css.as_str())
        .flatten()
    {
        let body = c[1].to_string();
        let body = body.as_str();
        if let (Some(a), Some(b)) = (
            colre.captures(body).ok().flatten(),
            bgre.captures(body).ok().flatten(),
        ) {
            if let Some(cr) = contrast(&a[1], &b[1]) {
                if cr < 4.5 {
                    low += 1;
                    worst = worst.min(cr);
                }
            }
        }
    }
    if low > 0 {
        add(
            "contrast",
            "important",
            format!(
                "Contrast sub 4,5:1 în {low} reguli CSS (cel mai slab {:.1}:1).",
                worst
            ),
            low,
        );
    }
    let hs: Vec<i32> = rxj(r"<h([1-6])\b", true)
        .captures_iter(no)
        .flatten()
        .map(|c| c[1].parse().unwrap())
        .collect();
    if !hs.contains(&1) && !hs.is_empty() {
        add("h1", "minor", "Nu există niciun titlu <h1>.".into(), 1);
    }
    if hs
        .iter()
        .enumerate()
        .any(|(i, h)| i > 0 && h - hs[i - 1] > 1)
    {
        add(
            "heading-skip",
            "minor",
            "Ierarhie de titluri cu salturi (de exemplu h2 urmat de h4).".into(),
            1,
        );
    }
    if m(&rxj(r"<(video|audio)\b[^>]*\bautoplay\b", true), no) {
        add(
            "autoplay",
            "important",
            "Media care pornește singură.".into(),
            1,
        );
    }
    if m(&rxj(r"<video\b", true), no) && !m(&rxj(r"<track\b", true), no) {
        add(
            "captions",
            "minor",
            "Video fără <track> pentru subtitrări.".into(),
            1,
        );
    }
    let pen: i64 = f
        .iter()
        .map(|x| {
            let w = match sv(&x["sev"]) {
                "important" => 10,
                "minor" => 3,
                _ => 0,
            };
            let c = x["count"].as_u64().unwrap_or(1) as f64;
            w * ((c / 3.0).ceil().clamp(1.0, 3.0) as i64)
        })
        .sum();
    json!({"findings": f, "score": (100 - pen).max(0), "limits": "Verificare statică: nu execută JavaScript și nu vede conținutul generat dinamic. Completează cu un test manual cu cititor de ecran și tastatură."})
}

/* ============================ privacy ============================ */
struct Tx {
    h: &'static str,
    upd: &'static str,
    who: &'static str,
    who_p: &'static str,
    coll: &'static str,
    none: &'static str,
    net: &'static str,
    trk: &'static str,
    perm: &'static str,
    perm_none: &'static str,
    third: &'static str,
    third_none: &'static str,
    third_p: &'static str,
    keep: &'static str,
    keep_p: &'static str,
    kids: &'static str,
    kids_p: &'static str,
    rights: &'static str,
    rights_p: &'static str,
    chg: &'static str,
    chg_p: &'static str,
    todo: &'static str,
}
const T_RO: Tx = Tx {
    h: "Politica de confidențialitate",
    upd: "Ultima actualizare",
    who: "Cine este responsabil",
    who_p: "Aplicația este publicată de {d}. Contact: {c}.",
    coll: "Ce date colectăm",
    none: "Auditul automat nu a detectat colectare sau trimitere de date. [de completat: confirmă că aplicația nu trimite date personale]",
    net: "Aplicația face cereri de rețea. Datele trimise sunt cele strict necesare funcției cerute de tine. Verifică și completează mai jos ce anume se trimite.",
    trk: "Au fost detectate componente de urmărire sau analiză. Descrie aici exact ce date colectează, scopul și baza legală.",
    perm: "Permisiuni folosite",
    perm_none: "Aplicația nu cere permisiuni speciale.",
    third: "Servicii și servere externe",
    third_none: "[de completat: confirmă că aplicația nu contactează servere ale unor terți]",
    third_p: "Aplicația poate contacta:",
    keep: "Cât timp păstrăm datele",
    keep_p: "Datele locale rămân pe dispozitiv până le ștergi sau dezinstalezi aplicația. Nu păstrăm copii pe servere proprii.",
    kids: "Copii",
    kids_p: "Aplicația nu se adresează în mod special copiilor sub 13 ani și nu colectează cu bună știință date de la ei.",
    rights: "Drepturile tale",
    rights_p: "Conform Regulamentului (UE) 2016/679 (GDPR) ai dreptul de acces, rectificare, ștergere, restricționare, portabilitate și opoziție, precum și dreptul de a depune plângere la autoritatea de protecție a datelor. Ne poți scrie la adresa de contact.",
    chg: "Modificări",
    chg_p: "Dacă politica se schimbă, publicăm versiunea nouă la această adresă, cu data actualizării.",
    todo: "[de completat]",
};
const T_EN: Tx = Tx {
    h: "Privacy Policy",
    upd: "Last updated",
    who: "Who is responsible",
    who_p: "The app is published by {d}. Contact: {c}.",
    coll: "What data we collect",
    none: "The automated audit detected no data collection or transmission. [to be completed: confirm that the app sends no personal data]",
    net: "The app makes network requests. Data sent is limited to what the feature you use needs. Review and complete below what exactly is sent.",
    trk: "Tracking or analytics components were detected. Describe here exactly which data they collect, why, and on what legal basis.",
    perm: "Permissions used",
    perm_none: "The app requests no special permissions.",
    third: "External services and servers",
    third_none: "[to be completed: confirm that the app contacts no third-party servers]",
    third_p: "The app may contact:",
    keep: "How long we keep data",
    keep_p: "Local data stays on your device until you delete it or uninstall the app. We keep no copies on our own servers.",
    kids: "Children",
    kids_p: "The app is not directed at children under 13 and does not knowingly collect their data.",
    rights: "Your rights",
    rights_p: "Under Regulation (EU) 2016/679 (GDPR) you have the right to access, rectify, erase, restrict, port and object to the processing of your data, and to lodge a complaint with a data-protection authority. Write to us at the contact address.",
    chg: "Changes",
    chg_p: "If this policy changes, we publish the new version at this address with its update date.",
    todo: "[to be completed]",
};
pub fn policy(
    name: &str,
    facts: &Value,
    developer: &str,
    contact: &str,
    lang: &str,
    date: &str,
) -> Value {
    let t = if lang == "en" { &T_EN } else { &T_RO };
    let lang = if lang == "en" { "en" } else { "ro" };
    let ro = lang == "ro";
    let mut w: Vec<&str> = vec![];
    if contact.is_empty() {
        w.push(if ro {
            "Nu ai dat un contact: politica are câmp de completat. Magazinele cer un contact real."
        } else {
            "No contact given: the policy has a field to complete."
        });
    }
    if developer.is_empty() {
        w.push(if ro {
            "Nu ai dat numele dezvoltatorului."
        } else {
            "Developer name missing."
        });
    }
    let (trk, net) = (
        facts["trackers"].as_bool().unwrap_or(false)
            || facts["trackers"].as_u64().unwrap_or(0) > 0
            || facts["trackers"].is_array() && !facts["trackers"].as_array().unwrap().is_empty(),
        facts["network"].as_bool().unwrap_or(false)
            || facts["network"].as_u64().unwrap_or(0) > 0
            || (facts["network"].is_array() && !facts["network"].as_array().unwrap().is_empty())
            || facts["network"].is_string() && !sv(&facts["network"]).is_empty(),
    );
    if trk {
        w.push(if ro {
            "Auditul a găsit urmăritoare: secțiunea de date trebuie completată de tine."
        } else {
            "Trackers were found: complete the data section yourself."
        });
    }
    if net && !trk {
        w.push(if ro {
            "Aplicația folosește rețeaua: descrie ce se trimite."
        } else {
            "The app uses the network: describe what is sent."
        });
    }
    let perms: Vec<&str> = facts["permissions"]
        .as_array()
        .map(|a| a.iter().map(sv).collect())
        .unwrap_or_default();
    let hosts: Vec<&str> = facts["externalHosts"]
        .as_array()
        .map(|a| a.iter().map(sv).take(20).collect())
        .unwrap_or_default();
    let who = t
        .who_p
        .replace(
            "{d}",
            if developer.is_empty() {
                t.todo
            } else {
                developer
            },
        )
        .replace("{c}", if contact.is_empty() { t.todo } else { contact });
    let li = |v: &[&str]| {
        v.iter()
            .map(|p| format!("<li>{}</li>", esc3(p)))
            .collect::<String>()
    };
    let body = [
        format!("<h2>{}</h2><p>{}</p>", t.who, esc3(&who)),
        format!(
            "<h2>{}</h2><p>{}</p>{}",
            t.coll,
            esc3(if trk {
                t.trk
            } else if net {
                t.net
            } else {
                t.none
            }),
            if net || trk {
                format!("<p>{}</p>", esc3(t.todo))
            } else {
                String::new()
            }
        ),
        format!(
            "<h2>{}</h2>{}",
            t.perm,
            if perms.is_empty() {
                format!("<p>{}</p>", t.perm_none)
            } else {
                format!("<ul>{}</ul>", li(&perms))
            }
        ),
        format!(
            "<h2>{}</h2>{}",
            t.third,
            if hosts.is_empty() {
                format!("<p>{}</p>", t.third_none)
            } else {
                format!("<p>{}</p><ul>{}</ul>", t.third_p, li(&hosts))
            }
        ),
        format!("<h2>{}</h2><p>{}</p>", t.keep, t.keep_p),
        format!("<h2>{}</h2><p>{}</p>", t.kids, t.kids_p),
        format!("<h2>{}</h2><p>{}</p>", t.rights, t.rights_p),
        format!("<h2>{}</h2><p>{}</p>", t.chg, t.chg_p),
    ]
    .join("\n");
    let html = format!(
        "<!doctype html>\n<html lang=\"{lang}\"><head><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width,initial-scale=1\"><title>{n} · {h}</title><style>body{{font:17px/1.6 system-ui,sans-serif;max-width:46rem;margin:2rem auto;padding:0 1rem;color:#1b1b1b;background:#fff}}h1{{font-size:1.7rem}}h2{{font-size:1.15rem;margin-top:1.6rem}}a{{color:#0b4f9c}}</style></head><body><main><h1>{n}: {h}</h1><p>{u}: {d}</p>\n{body}\n</main></body></html>\n",
        n = esc3(name),
        h = t.h,
        u = t.upd,
        d = esc3(date)
    );
    let complete = !(html.contains("[de completat]") || html.contains("[to be completed]"));
    json!({"html": html, "warnings": w, "complete": complete})
}

/* ============================ submission ============================ */
fn lim(store: &str) -> Value {
    match store {
        "play" => json!({"name": 30, "short": 80, "full": 4000}),
        "appstore" => {
            json!({"name": 30, "subtitle": 30, "promo": 170, "full": 4000, "keywords": 100})
        }
        "msstore" => json!({"name": 100, "short": 100, "full": 10000}),
        _ => json!({"name": 50, "short": 120, "full": 4000}),
    }
}
pub fn limits() -> Value {
    json!({"play": lim("play"), "appstore": lim("appstore"), "msstore": lim("msstore"), "generic": lim("generic")})
}
fn clip(s: &str, n: usize) -> String {
    let c: Vec<char> = s.chars().collect();
    if c.len() <= n {
        return s.to_string();
    }
    let cut: String = c[..n - 1].iter().collect();
    format!("{}…", rxj(r"\s+\S*$", false).replace(&cut, ""))
}
fn para(md: &str) -> Vec<String> {
    let (split, head, junk, link, ws, url) = (
        rxj(r"\n\s*\n", false),
        rxj(r"(?m)^#+\s.*$", false),
        rxj(r"[*_`>]", false),
        rxj(r"\[([^\]]+)\]\([^)]+\)", false),
        rxj(r"\s+", false),
        rxj(r"^https?://", false),
    );
    split
        .split(md)
        .flatten()
        .map(|p| {
            let p = head.replace_all(p, "");
            let p = junk.replace_all(&p, "");
            let p = link.replace_all(&p, "$1");
            ws.replace_all(&p, " ").trim().to_string()
        })
        .filter(|p| p.chars().count() > 30 && !m(&url, p))
        .collect()
}
fn title_of(md: &str, fallback: &str) -> String {
    let t = rxj(r"(?m)^#\s+(.+)$", false)
        .captures(md)
        .ok()
        .flatten()
        .map(|c| c[1].to_string())
        .unwrap_or_else(|| fallback.to_string());
    rxj(r"[*_`]", false).replace_all(&t, "").trim().to_string()
}
pub fn data_safety(facts: &Value) -> Vec<(String, String)> {
    let perms: Vec<&str> = facts["permissions"]
        .as_array()
        .map(|a| a.iter().map(sv).collect())
        .unwrap_or_default();
    let uses = |re: &str| {
        let r = rxj(re, false);
        perms.iter().any(|p| m(&r, p))
    };
    let trackers = !facts["trackers"].is_null()
        && facts["trackers"] != json!(false)
        && facts["trackers"] != json!(0)
        && facts["trackers"] != json!([]);
    let network = !facts["network"].is_null()
        && facts["network"] != json!(false)
        && facts["network"] != json!(0)
        && facts["network"] != json!([])
        && facts["network"] != json!("");
    let hosts: Vec<&str> = facts["externalHosts"]
        .as_array()
        .map(|a| a.iter().map(sv).collect())
        .unwrap_or_default();
    let r = |a: &str, b: String| (a.to_string(), b);
    vec![
        r(
            "Colectează date personale",
            if trackers {
                "DA (urmărire/analitice detectate): declară tipurile exacte".into()
            } else if network {
                "Verifică: aplicația face cereri de rețea; declară ce trimite".into()
            } else {
                "[de completat: confirmă că aplicația nu trimite date] (auditul nu a detectat rețea sau urmăritoare)".into()
            },
        ),
        r(
            "Partajează date cu terți",
            if trackers {
                "DA, probabil (urmăritoare)".into()
            } else if !hosts.is_empty() {
                format!(
                    "Verifică serverele contactate: {}",
                    hosts.iter().take(6).cloned().collect::<Vec<_>>().join(", ")
                )
            } else {
                "[de completat: confirmă] (auditul nu a detectat servere externe)".into()
            },
        ),
        r(
            "Locație",
            if uses("LOCATION") {
                "Permisiune de locație prezentă: declară".into()
            } else {
                "Nicio permisiune de locație".into()
            },
        ),
        r(
            "Fotografii / fișiere",
            if uses("STORAGE|MEDIA|CAMERA") {
                "Acces la stocare sau cameră: declară".into()
            } else {
                "Nicio permisiune de stocare sau cameră".into()
            },
        ),
        r(
            "Microfon",
            if uses("RECORD_AUDIO") {
                "Permisiune de microfon prezentă: declară".into()
            } else {
                "Nicio permisiune de microfon".into()
            },
        ),
        r(
            "Contacte, SMS, apeluri",
            if uses("CONTACTS|SMS|CALL_LOG|PHONE") {
                "Permisiuni sensibile prezente: justificare obligatorie".into()
            } else {
                "Niciuna".into()
            },
        ),
        r(
            "Datele sunt criptate în tranzit",
            if network {
                "Verifică: folosești doar HTTPS".into()
            } else {
                "[de completat: confirmă că nu există trafic]".into()
            },
        ),
        r(
            "Utilizatorul poate cere ștergerea datelor",
            if network {
                "Trebuie să existe o cale (e-mail sau în aplicație)".into()
            } else {
                "[de completat: confirmă că datele rămân doar local]".into()
            },
        ),
    ]
}
pub fn listing_of(name: &str, facts: &Value) -> Value {
    let md = sv(&facts["readme"]);
    let ps = para(md);
    let title = title_of(md, name);
    let short = ps
        .first()
        .cloned()
        .unwrap_or_else(|| format!("{name}: aplicație gratuită, fără cont și fără urmărire."));
    let full = if ps.is_empty() {
        short.clone()
    } else {
        ps.iter().take(6).cloned().collect::<Vec<_>>().join("\n\n")
    };
    json!({"title": title, "short": short, "full": full, "hasText": !ps.is_empty()})
}
pub fn build_kit(
    name: &str,
    facts: &Value,
    findings: &Value,
    profile: &Value,
    repo_url: &str,
) -> Value {
    let md = sv(&facts["readme"]);
    let ps = para(md);
    let title = title_of(md, name);
    let short = ps
        .first()
        .cloned()
        .unwrap_or_else(|| format!("{name}: aplicație gratuită, fără cont și fără urmărire."));
    let full = if ps.is_empty() {
        short.clone()
    } else {
        ps.iter().take(6).cloned().collect::<Vec<_>>().join("\n\n")
    };
    let mut warns: Vec<String> = vec![];
    if ps.is_empty() {
        warns.push("README-ul nu are paragrafe descriptive: textele de mai jos sunt generice. Scrie descrieri proprii, diferite pentru fiecare aplicație.".into());
    }
    let ds = data_safety(facts);
    let ds_txt = ds
        .iter()
        .map(|(a, b)| format!("- **{a}:** {b}"))
        .collect::<Vec<_>>()
        .join("\n");
    let field = |label: &str, val: &str, max: Option<usize>| {
        let n = val.chars().count();
        format!(
            "### {label}{}\n\n{val}\n{}",
            max.map(|m| format!(" (maxim {m} caractere; acum {n})"))
                .unwrap_or_default(),
            match max {
                Some(m) if n > m => format!(
                    "\n> Depășește limita cu {} caractere; textul propus este tăiat în versiunea de sus.\n",
                    n - m
                ),
                _ => String::new(),
            }
        )
    };
    let priv_ = profile["privacyUrl"]
        .as_str()
        .filter(|s| !s.is_empty())
        .unwrap_or("(adresa politicii de confidențialitate; obligatorie)");
    let sup = profile["email"]
        .as_str()
        .filter(|s| !s.is_empty())
        .or(profile["supportEmail"].as_str().filter(|s| !s.is_empty()))
        .unwrap_or("(e-mail de contact)");
    let trader = "- **Declarație de comerciant (UE):** Apple și Google Play cer să declari dacă acționezi ca „trader\" și, dacă da, adresa și datele de contact. Verifică cerința curentă în consola fiecărui magazin.";
    let g = |l: &Value, k: &str| l[k].as_u64().unwrap_or(0) as usize;
    let common = |l: &Value| {
        [
            field("Nume", &clip(&title, g(l, "name")), Some(g(l, "name"))),
            field(
                "Descriere scurtă",
                &clip(&short, if g(l, "short") > 0 { g(l, "short") } else { 80 }),
                Some(if g(l, "short") > 0 { g(l, "short") } else { 80 }),
            ),
            field(
                "Descriere completă",
                &clip(&full, g(l, "full")),
                Some(g(l, "full")),
            ),
        ]
        .join("\n")
    };
    let (play, app, ms, gn) = (lim("play"), lim("appstore"), lim("msstore"), lim("generic"));
    let mut files = Map::new();
    files.insert("google-play.md".into(), json!(format!("# {name}: Google Play\n\n{}\n## Formular „Data safety” (sugestii din audit; confirmă tu)\n\n{ds_txt}\n\n## De pregătit\n\n- Politică de confidențialitate: {priv_}\n- Contact: {sup}\n- Pictogramă 512×512, grafică de prezentare 1024×500, minimum 2 capturi de ecran\n- Chestionar de clasificare de conținut (IARC)\n- Pentru conturi personale noi: test închis cu minimum 12 testeri, 14 zile\n{trader}\n", common(&play))));
    let kw: Vec<String> = {
        let mut v: Vec<String> = vec![];
        for w in rxj(r"\W+", false).split(&title.to_lowercase()).flatten() {
            if w.chars().count() > 3 && !v.iter().any(|x| x == w) {
                v.push(w.to_string());
            }
        }
        v
    };
    files.insert("app-store.md".into(), json!(format!("# {name}: App Store\n\n{}\n{}\n{}\n{}\n{}\n## Etichete de confidențialitate (sugestii din audit; confirmă tu)\n\n{ds_txt}\n\n## Note pentru recenzent\n\n- Spune ce face aplicația nativ și ce nu poate face un site (offline, fișiere locale, notificări). Aplicațiile care sunt doar un site reambalat sunt respinse (4.2).\n- Cont de test: nu este necesar dacă aplicația nu are autentificare.\n\n## De pregătit\n\n- URL politică de confidențialitate: {priv_}; URL de suport: {}\n- Capturi de ecran pentru dimensiunile cerute de Apple; clasificare pe vârstă\n{trader}\n",
        field("Nume", &clip(&title, g(&app, "name")), Some(g(&app, "name"))), field("Subtitlu", &clip(&short, g(&app, "subtitle")), Some(g(&app, "subtitle"))), field("Text promoțional", &clip(&short, g(&app, "promo")), Some(g(&app, "promo"))), field("Descriere", &clip(&full, g(&app, "full")), Some(g(&app, "full"))),
        field("Cuvinte-cheie (separate prin virgulă)", &clip(&kw.join(","), g(&app, "keywords")), Some(g(&app, "keywords"))), if repo_url.is_empty() { "(pagina de suport)" } else { repo_url })));
    files.insert("microsoft-store.md".into(), json!(format!("# {name}: Microsoft Store\n\n{}\n## Note pentru certificare\n\n- Politica 10.1 cere funcție și valoare distincte: explică ce aduce aplicația față de celelalte aplicații ale tale.\n- Informații de confidențialitate: {priv_}\n\n## Sugestii pentru declarații\n\n{ds_txt}\n\n## De pregătit\n\n- Pictograme și capturi de ecran; clasificare IARC; categoria potrivită\n", common(&ms))));
    files.insert("alte-magazine.md".into(), json!(format!("# {name}: alte magazine\n\n{}\n## Fișiere de metadate\n\n- F-Droid / IzzyOnDroid: `fastlane/metadata/android/<limbă>/{{title,short_description,full_description}}.txt` (auditul le poate crea)\n- Flathub: `*.metainfo.xml` cu descriere, capturi de ecran și licență\n- Snap: `snapcraft.yaml` cu `summary` și `description`\n- winget: manifest generat de workflow la fiecare versiune\n\n## Date de confidențialitate (sugestii)\n\n{ds_txt}\n", common(&gn))));
    let blockers: Vec<String> = findings
        .as_array()
        .map(|a| {
            a.iter()
                .filter(|f| f["sev"] == "blocant")
                .map(|f| format!("- {}", sv(&f["msg"])))
                .collect()
        })
        .unwrap_or_default();
    files.insert("LEAGA-ME.md".into(), json!(format!("# {name}: înainte de trimitere\n\n{}\n\n{}\n\nVerifică toate câmpurile în consola magazinului: regulile și limitele se schimbă.\n", if blockers.is_empty() { "Auditul nu a găsit probleme blocante.".to_string() } else { format!("## Probleme blocante din audit\n\n{}", blockers.join("\n")) }, warns.iter().map(|w| format!("> {w}")).collect::<Vec<_>>().join("\n"))));
    json!({"files": files, "warnings": warns, "limits": limits()})
}

/* ============================ assistant ============================ */
pub fn console_of(store: &str) -> Value {
    let (n, u) = match store {
        "play" => ("Google Play Console", "https://play.google.com/console"),
        "appstore" => ("App Store Connect", "https://appstoreconnect.apple.com"),
        "msstore" => (
            "Microsoft Partner Center",
            "https://partner.microsoft.com/dashboard",
        ),
        "huawei" => (
            "Huawei AppGallery Connect",
            "https://developer.huawei.com/consumer/en/console",
        ),
        "galaxy" => ("Samsung Seller Office", "https://seller.samsungapps.com"),
        "amazon" => (
            "Amazon Developer Console",
            "https://developer.amazon.com/apps-and-games",
        ),
        "snap" => ("Snapcraft dashboard", "https://snapcraft.io/snaps"),
        "extensions" => (
            "Firefox Add-on Developer Hub",
            "https://addons.mozilla.org/developers/",
        ),
        _ => (store, ""),
    };
    json!({"name": n, "url": u})
}
pub fn checklist(
    repo: &str,
    store: &str,
    listing: &Value,
    privacy_url: Option<&str>,
    shots: &[String],
    icon: Option<&str>,
    translations_dir: Option<&str>,
    answers: &[(String, String)],
    progress: &Value,
) -> Value {
    let c = console_of(store);
    let mut steps: Vec<Value> = vec![];
    let mut add = |id: &str, title: &str, kind: &str, extra: Value| {
        let mut s = json!({"id": id, "title": title, "kind": kind, "done": progress[id].as_bool().unwrap_or(false) || (progress[id].is_string() && !sv(&progress[id]).is_empty())});
        if let Some(o) = extra.as_object() {
            for (k, v) in o {
                s[k] = v.clone();
            }
        }
        steps.push(s);
    };
    add(
        "open",
        &format!("Deschide {} și alege aplicația", sv(&c["name"])),
        "link",
        json!({"url": c["url"], "note": "Contul îl creezi și îl confirmi tu (verificare, 2FA, plăți). PECETE nu face asta."}),
    );
    for (k, t) in [
        ("title", "Numele aplicației"),
        ("short", "Descrierea scurtă"),
        ("full", "Descrierea completă"),
    ] {
        if !sv(&listing[k]).is_empty() {
            add(k, t, "copy", json!({"value": listing[k]}));
        }
    }
    if sv(&listing["title"]).is_empty() || sv(&listing["full"]).is_empty() {
        add(
            "text-missing",
            "Scrie descrierea (README-ul nu are suficient text)",
            "check",
            json!({"note": "PECETE nu inventează texte."}),
        );
    }
    match privacy_url {
        Some(u) => add(
            "privacy",
            "Adresa politicii de confidențialitate",
            "copy",
            json!({"value": u}),
        ),
        None => add(
            "privacy",
            "Adresa politicii de confidențialitate",
            "check",
            json!({"note": "Generează și publică politica (pasul 9), apoi revino."}),
        ),
    }
    if let Some(i) = icon {
        add("icon", "Pictograma", "file", json!({"path": i}));
    }
    if !shots.is_empty() {
        add(
            "shots",
            &format!("Capturile de ecran ({})", shots.len()),
            "file",
            json!({"paths": shots}),
        );
    } else {
        add(
            "shots-missing",
            "Generează capturile de ecran (pasul 9)",
            "check",
            json!({}),
        );
    }
    if let Some(t) = translations_dir {
        add(
            "translations",
            "Traducerile (după revizuire)",
            "file",
            json!({"path": t}),
        );
    }
    for (i, (q, a)) in answers.iter().enumerate() {
        add(
            &format!("ans{i}"),
            q,
            "copy",
            json!({"value": a, "note": "Răspuns sugerat de audit. Confirmă-l tu."}),
        );
    }
    let ratings = match store {
        "play" => Some("Completează chestionarul IARC (Clasificarea conținutului)."),
        "appstore" => Some("Completează chestionarul de vârstă (Age Rating)."),
        "msstore" => Some("Completează chestionarul IARC."),
        "huawei" | "galaxy" => Some("Completează clasificarea de vârstă."),
        "amazon" => Some("Completează clasificarea de conținut."),
        _ => None,
    };
    if let Some(r) = ratings {
        add("rating", r, "check", json!({}));
    }
    let up = match store {
        "play" => {
            Some("Încarcă fișierul .aab semnat (nu .apk) în pista de testare, apoi în producție.")
        }
        "appstore" => Some("Încarcă build-ul din TestFlight și atașează-l la versiune."),
        "msstore" => Some("Încarcă pachetul .msix sau .msixbundle semnat."),
        "huawei" | "galaxy" => Some("Încarcă .apk sau .aab."),
        "amazon" => Some("Încarcă .apk."),
        "snap" => Some("Publică cu snapcraft; canalul „stable” după testare."),
        "extensions" => Some("Încarcă .zip-ul extensiei."),
        _ => None,
    };
    if let Some(u) = up {
        add("upload", u, "check", json!({}));
    }
    add(
        "submit",
        "Trimite la verificare, apoi notează în planul PECETE (pasul 8) rezultatul",
        "check",
        json!({}),
    );
    let done = steps.iter().filter(|s| s["done"] == true).count();
    let total = steps.len();
    json!({"repo": repo, "store": store, "console": c, "steps": steps, "done": done, "total": total})
}

/* ============================ site ============================ */
fn os_of(n: &str) -> &'static str {
    if m(&rxj(r"\.(exe|msi|msix|appx)$|win", true), n) {
        "Windows"
    } else if m(&rxj(r"\.(dmg|pkg)$|mac|darwin|osx", true), n) {
        "macOS"
    } else if m(&rxj(r"\.apk$|\.aab$", true), n) {
        "Android"
    } else if m(&rxj(r"\.ipa$", true), n) {
        "iOS"
    } else if m(&rxj(r"\.(deb|rpm|appimage|snap|flatpak)$|linux", true), n) {
        "Linux"
    } else if m(&rxj(r"\.(zip|xpi|crx)$", true), n) {
        "Extensie"
    } else {
        "Altele"
    }
}
pub fn build_site(apps: &[Value], title: &str, revoked: &[Value]) -> String {
    let skip = rxj(r"SHA256SUMS|\.sig$|PECETE-TAG", true);
    let rows: Vec<String> = apps.iter().map(|a| {
        let repo = sv(&a["repo"]); let name = repo.split('/').nth(1).unwrap_or(""); let assets = a["assets"].as_array().cloned().unwrap_or_default();
        let mut groups: Vec<(&str, Vec<&Value>)> = vec![];
        for x in assets.iter() { if m(&skip, sv(&x["name"])) { continue; } let o = os_of(sv(&x["name"])); match groups.iter_mut().find(|g| g.0 == o) { Some(g) => g.1.push(x), None => groups.push((o, vec![x])) } }
        let btn = if groups.is_empty() { "<p class=\"mut\">Nicio versiune publicată încă.</p>".to_string() } else { groups.iter().map(|(os, l)| format!("<div class=\"os\"><b>{}</b>{}</div>", esc(os), l.iter().map(|x| format!("<a href=\"{}\" rel=\"noopener\">{}</a>", esc(sv(&x["url"])), esc(sv(&x["name"])))).collect::<String>())).collect::<Vec<_>>().join("") };
        let sum = assets.iter().find(|x| sv(&x["name"]) == "SHA256SUMS"); let sig = assets.iter().find(|x| sv(&x["name"]) == "SHA256SUMS.sig");
        let kid = esc(sv(&a["keyId"]));
        format!("<article id=\"{ln}\" data-n=\"{ln}\"><h2>{n} <small>{tag}</small></h2>{desc}{btn}\n<details><summary>Verifică descărcarea</summary><p>Instalare verificată (Linux/macOS):</p><pre>curl -fsSL https://raw.githubusercontent.com/{repo}/HEAD/.pecete/install.sh | PECETE_KEYID={kid} sh</pre>\n<p>Windows (PowerShell):</p><pre>$env:PECETE_KEYID='{kid}'; irm https://raw.githubusercontent.com/{repo}/HEAD/.pecete/install.ps1 | iex</pre>\n<p>Amprenta cheii: <code>{kid2}</code>{s}{g}</p></details></article>",
            ln = esc(&name.to_lowercase()), n = esc(name), tag = esc(sv(&a["tag"])), desc = if sv(&a["desc"]).is_empty() { String::new() } else { format!("<p>{}</p>", esc(sv(&a["desc"]))) }, repo = esc(repo),
            kid2 = if kid.is_empty() { "necunoscută".to_string() } else { kid.clone() },
            s = sum.map(|x| format!(" · <a href=\"{}\">SHA256SUMS</a>", esc(sv(&x["url"])))).unwrap_or_default(), g = sig.map(|x| format!(" · <a href=\"{}\">semnătură</a>", esc(sv(&x["url"])))).unwrap_or_default())
    }).collect();
    let rev = if revoked.is_empty() {
        String::new()
    } else {
        format!(
            "<section class=\"rev\"><h2>Chei revocate</h2><p>Nu instala nimic semnat cu aceste chei:</p><ul>{}</ul></section>",
            revoked
                .iter()
                .map(|r| format!(
                    "<li><code>{}</code> ({}, {}): {}</li>",
                    esc(sv(&r["keyId"])),
                    esc(sv(&r["repo"])),
                    esc(&chars(sv(&r["at"]), 10)),
                    esc(sv(&r["reason"]))
                ))
                .collect::<String>()
        )
    };
    let t = esc(title);
    format!(
        "<!doctype html><html lang=\"ro\"><head><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width,initial-scale=1\"><title>{t}</title>\n{SITE_CSS}</head><body>\n<header><h1>{t}</h1><p class=\"mut\">Fiecare fișier este semnat cu o cheie proprie aplicației. Instalatorii de mai jos refuză orice fișier a cărui semnătură nu se potrivește.</p><input id=\"q\" type=\"search\" placeholder=\"Caută o aplicație\" aria-label=\"Caută o aplicație\"></header>\n<main>{}{rev}</main><script>document.getElementById('q').oninput=e=>{{const v=e.target.value.toLowerCase();document.querySelectorAll('article').forEach(a=>a.hidden=!a.dataset.n.includes(v))}}</script></body></html>",
        rows.join("\n")
    )
}
const SITE_CSS: &str = "<style>:root{--bg:#f4f1ea;--ink:#1c2230;--mut:#5d6679;--line:#d8d1c0;--acc:#1f4e79}@media(prefers-color-scheme:dark){:root{--bg:#10151f;--ink:#e9ecf3;--mut:#9aa5bd;--line:#2a3550;--acc:#8fc1f0}}\n*{box-sizing:border-box}body{margin:0;background:var(--bg);color:var(--ink);font:16px/1.55 system-ui,sans-serif}header,main{max-width:860px;margin:auto;padding:18px}\ninput{width:100%;padding:10px 12px;border:1px solid var(--line);border-radius:8px;background:transparent;color:inherit;font:inherit}\narticle{border-top:1px solid var(--line);padding:14px 0}h1{font-size:24px;margin:.2em 0}h2{font-size:19px;margin:.2em 0}small,.mut{color:var(--mut);font-weight:400}\n.os{display:flex;flex-wrap:wrap;gap:6px;align-items:center;margin:4px 0}.os b{min-width:84px}.os a{border:1px solid var(--line);border-radius:8px;padding:4px 10px;color:var(--acc);text-decoration:none}.os a:hover,.os a:focus-visible{border-color:var(--acc)}\npre{overflow:auto;background:rgba(127,127,127,.12);padding:8px;border-radius:6px;font-size:13px}.rev{border:1px solid #b33;border-radius:8px;padding:0 14px;margin-top:20px}summary{cursor:pointer}</style>";

/* ============================ build incremental ============================ */
pub struct BuildCache {
    path: std::path::PathBuf,
    pub d: Value,
}
impl BuildCache {
    pub fn open(path: &std::path::Path) -> BuildCache {
        let d = std::fs::read_to_string(path)
            .ok()
            .and_then(|s| serde_json::from_str(&s).ok())
            .filter(|v: &Value| v.is_object())
            .unwrap_or(json!({}));
        BuildCache {
            path: path.to_path_buf(),
            d,
        }
    }
    fn save(&self) {
        let _ = write_atomic(
            &self.path,
            serde_json::to_string_pretty(&self.d).unwrap().as_bytes(),
            false,
        );
    }
    pub fn mark(&mut self, repo: &str, sha: &str, now: i64) -> R<()> {
        if !m(&Regex::new(r"^[0-9a-f]{7,64}$").unwrap(), sha) {
            return err("SHA invalid");
        }
        self.d[repo] = json!({"sha": sha, "at": iso_ms(now)});
        self.save();
        Ok(())
    }
    pub fn plan(
        &self,
        heads: &[(String, Option<String>)],
        force: bool,
        settings_hash: &str,
    ) -> Vec<Value> {
        heads.iter().map(|(repo, sha)| {
            let prev = &self.d[repo.as_str()];
            let Some(sha) = sha else { return json!({"repo": repo, "changed": true, "reason": "nu am putut citi commitul curent: se tratează ca schimbat", "sha": null}); };
            if force { return json!({"repo": repo, "changed": true, "reason": "forțat", "sha": sha}); }
            if prev.is_null() { return json!({"repo": repo, "changed": true, "reason": "nesemnată încă", "sha": sha}); }
            let (psha, pat) = (sv(&prev["sha"]), chars(sv(&prev["at"]), 10));
            if psha != sha { return json!({"repo": repo, "changed": true, "reason": format!("cod nou față de {} ({})", chars(psha, 7), pat), "sha": sha}); }
            if !settings_hash.is_empty() && !prev["settings"].is_null() && sv(&prev["settings"]) != settings_hash { return json!({"repo": repo, "changed": true, "reason": "setările de semnare s-au schimbat", "sha": sha}); }
            json!({"repo": repo, "changed": false, "reason": format!("neschimbată din {pat}"), "sha": sha})
        }).collect()
    }
}
