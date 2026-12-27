// SPDX-License-Identifier: Apache-2.0
//! Tablou de respingeri, calibrarea scorurilor și alegerea aplicațiilor-pilot.
use fancy_regex::Regex;
use serde_json::{Map, Value, json};

pub fn categorize(note: &str) -> &'static str {
    let cat: [(&str, &str); 7] = [
        (
            "confidențialitate",
            r"(?i)privacy|confiden|data safety|5\.1|politic",
        ),
        (
            "metadate",
            r"(?i)metadata|metadate|descri|screenshot|captur|2\.3|keyword|titl",
        ),
        (
            "funcționalitate minimă / duplicat",
            r"(?i)4\.3|4\.2|spam|minimum functionality|duplicat|similar|template|șablon|repackag",
        ),
        (
            "stabilitate",
            r"(?i)crash|bug|nu pornește|2\.1|blochează|freeze",
        ),
        ("plăți", r"(?i)payment|plăț|3\.1|billing|in-app"),
        (
            "conținut",
            r"(?i)content|conținut|medical|health|sănătate|1\.[0-9]|abusive|ofensator",
        ),
        (
            "semnare / pachet",
            r"(?i)sign|semn|certific|package|manifest|10\.1|target ?sdk",
        ),
    ];
    for (n, p) in cat {
        if Regex::new(p).unwrap().is_match(note).unwrap_or(false) {
            return n;
        }
    }
    "altele"
}
pub fn rejections(items: &Map<String, Value>) -> Value {
    let rej: Vec<&Value> = items
        .values()
        .filter(|i| i["status"] == "rejected")
        .collect();
    let (mut by_store, mut by_cat): (Map<String, Value>, Vec<(String, Vec<String>)>) =
        (Map::new(), vec![]);
    for i in &rej {
        let note = i["note"].as_str().unwrap_or("");
        let cat = categorize(note);
        let st = i["store"].as_str().unwrap_or("").to_string();
        let e = by_store.entry(st).or_insert_with(|| json!([]));
        e.as_array_mut()
            .unwrap()
            .push(json!({"repo": i["repo"], "note": note, "cat": cat, "at": i["decidedAt"]}));
        let repo = i["repo"].as_str().unwrap_or("").to_string();
        match by_cat.iter_mut().find(|(c, _)| c == cat) {
            Some((_, v)) => {
                if !v.contains(&repo) {
                    v.push(repo);
                }
            }
            None => by_cat.push((cat.to_string(), vec![repo])),
        }
    }
    let repeated: Vec<Value> = by_cat.iter().filter(|(_, s)| s.len() >= 2).map(|(c, s)| json!({"cat": c, "apps": s, "hint": format!("Aceeași categorie („{c}”) la {} aplicații: repară cauza în toate înainte de următorul val.", s.len())})).collect();
    let decided = items
        .values()
        .filter(|i| i["status"] == "live" || i["status"] == "rejected")
        .count();
    let cats: Map<String, Value> = by_cat
        .iter()
        .map(|(c, s)| (c.clone(), json!(s.len())))
        .collect();
    json!({"total": rej.len(), "decided": decided, "rate": if decided > 0 { json!(rej.len() as f64 / decided as f64) } else { Value::Null }, "byStore": by_store, "categories": cats, "repeated": repeated})
}
pub fn calibration(items: &Map<String, Value>) -> Value {
    let done: Vec<&Value> = items
        .values()
        .filter(|i| (i["status"] == "live" || i["status"] == "rejected") && i["score"].is_number())
        .collect();
    let b: Vec<Value> = [(0, 39), (40, 59), (60, 79), (80, 100)].iter().map(|(lo, hi)| {
        let m: Vec<&&Value> = done.iter().filter(|i| { let s = i["score"].as_f64().unwrap_or(-1.0); s >= *lo as f64 && s <= *hi as f64 }).collect();
        let ok = m.iter().filter(|i| i["status"] == "live").count();
        json!({"range": format!("{lo}-{hi}"), "n": m.len(), "accepted": ok, "rate": if m.is_empty() { Value::Null } else { json!(ok as f64 / m.len() as f64) }})
    }).collect();
    let enough = done.len() >= 10;
    let mut note = if enough {
        String::new()
    } else {
        format!(
            "Doar {} decizii cu scor: prea puține pentru concluzii (minimum 10).",
            done.len()
        )
    };
    if enough {
        let (hi, lo) = (&b[3], &b[0]);
        note = if hi["n"].as_i64().unwrap_or(0) >= 3
            && lo["n"].as_i64().unwrap_or(0) >= 3
            && hi["rate"].is_number()
            && lo["rate"].is_number()
            && hi["rate"].as_f64() <= lo["rate"].as_f64()
        {
            "Scorurile mari nu prezic mai bine decât cele mici: euristica trebuie revăzută.".into()
        } else {
            "Tendință rezonabilă; continuă să colectezi rezultate.".into()
        };
    }
    json!({"n": done.len(), "buckets": b, "enough": enough, "note": note})
}
/// Alege până la 3 aplicații de tipuri diferite, cu scor bun și asemănare mică, pentru primul val de probă.
pub fn pilot(apps: &[Value]) -> Vec<Value> {
    let mut v: Vec<&Value> = apps.iter().filter(|x| x["ready"] != false).collect();
    v.sort_by(|a, b| {
        b["score"]
            .as_f64()
            .unwrap_or(0.0)
            .partial_cmp(&a["score"].as_f64().unwrap_or(0.0))
            .unwrap()
            .then(
                a["sim"]
                    .as_f64()
                    .unwrap_or(0.0)
                    .partial_cmp(&b["sim"].as_f64().unwrap_or(0.0))
                    .unwrap(),
            )
    });
    let (mut seen, mut out): (Vec<String>, Vec<Value>) = (vec![], vec![]);
    for a in v {
        let kind = a["kind"].as_str().unwrap_or("").to_string();
        if seen.contains(&kind) || a["sim"].as_f64().unwrap_or(0.0) >= 0.6 {
            continue;
        }
        seen.push(kind.clone());
        let sc = a["score"]
            .as_f64()
            .map(|s| s.to_string())
            .unwrap_or("?".into());
        let sim = a["sim"]
            .as_f64()
            .map(|s| format!(", asemănare {}%", (s * 100.0).round()))
            .unwrap_or_default();
        out.push(json!({"repo": a["repo"], "kind": kind, "score": a["score"], "why": format!("tip {kind}, scor {sc}{sim}")}));
        if out.len() == 3 {
            break;
        }
    }
    out
}
