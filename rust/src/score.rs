// SPDX-License-Identifier: Apache-2.0
//! Estimare euristică a șansei de acceptare, pe aplicație și magazin. NU e o probabilitate măsurată.
use serde_json::{Value, json};
use std::collections::HashMap;

fn base(kind: &str, store: &str) -> Option<i64> {
    let t: &[(&str, i64)] = match kind {
        "rust" => &[
            ("winget", 85),
            ("msstore", 70),
            ("snap", 80),
            ("flathub", 65),
            ("itch", 90),
            ("play", 0),
            ("appstore", 0),
        ],
        "android" => &[
            ("play", 60),
            ("fdroid", 55),
            ("izzy", 80),
            ("galaxy", 60),
            ("huawei", 60),
        ],
        "ios" => &[("appstore", 50), ("altstore", 85)],
        "extension" => &[("extensions", 75)],
        "html" => &[
            ("itch", 90),
            ("msstore", 35),
            ("play", 22),
            ("appstore", 12),
        ],
        "node" => &[("snap", 60), ("winget", 60), ("itch", 70)],
        "other" => &[("itch", 70)],
        _ => &[],
    };
    t.iter().find(|(s, _)| *s == store).map(|(_, v)| *v)
}
fn pen(sev: &str) -> f64 {
    match sev {
        "blocant" => 30.0,
        "avertisment" => 6.0,
        "sugestie" => 1.0,
        _ => 0.0,
    }
}

#[derive(Clone, Debug, Default)]
pub struct Extra {
    pub native: bool,
    pub sim: Option<f64>,
    pub sim_with: Option<String>,
    pub common: Option<f64>,
}
pub struct Scored {
    pub score: i64,
    pub reasons: Vec<String>,
}

/// `audit`: rezultatul auditului ca JSON (cu „findings”).
pub fn score_app(kind: &str, store: &str, audit: Option<&Value>, ex: &Extra) -> Scored {
    let b = match base(kind, store) {
        Some(b) if b != 0 => b,
        _ => {
            return Scored {
                score: 0,
                reasons: vec!["Combinația tip/magazin nu e recomandată.".into()],
            };
        }
    };
    let mut s = b as f64;
    let mut reasons = vec![format!("Pornire {b} ({kind} pe {store}).")];
    if kind == "html" && ex.native {
        s += 30.0;
        reasons.push("+30 funcții native confirmate (nu e doar un site reambalat).".into());
    }
    if let Some(a) = audit {
        let mut cap = false;
        for f in a["findings"].as_array().cloned().unwrap_or_default() {
            let stores = f["stores"].as_array().cloned().unwrap_or_default();
            if !stores.is_empty() && !stores.iter().any(|x| x == store) {
                continue;
            }
            let sev = f["sev"].as_str().unwrap_or("");
            let p = pen(sev);
            if p == 0.0 {
                continue;
            }
            s -= p;
            if sev == "blocant" {
                cap = true;
            }
            if p >= 6.0 {
                reasons.push(format!(
                    "-{} {}: {}",
                    p as i64,
                    sev,
                    f["msg"].as_str().unwrap_or("")
                ));
            }
        }
        if cap {
            s = s.min(40.0);
        }
    } else {
        s -= 8.0;
        reasons.push("-8 fără audit rulat încă.".into());
    }
    if let Some(sim) = ex.sim {
        if sim >= 0.4 {
            let big = ["play", "appstore", "msstore", "galaxy", "huawei"].contains(&store);
            let d = (if sim >= 0.8 {
                35.0
            } else if sim >= 0.6 {
                20.0
            } else {
                10.0
            }) * if big { 1.0 } else { 0.5 };
            s -= d;
            reasons.push(format!(
                "-{} asemănare {}% cu {}.",
                d,
                (sim * 100.0).round(),
                ex.sim_with.as_deref().unwrap_or("altă aplicație")
            ));
        }
    }
    if let Some(c) = ex.common {
        if c >= 0.5 && ["play", "appstore", "msstore"].contains(&store) {
            s -= 8.0;
            reasons.push("-8 mare parte din cod este șablon comun cu alte aplicații.".into());
        }
    }
    Scored {
        score: s.clamp(0.0, 100.0).round() as i64,
        reasons,
    }
}

/// Comparare de nume apropiată de `localeCompare`: fără diferență de majuscule întâi, minusculele înaintea majusculelor la egalitate.
pub fn locale_cmp(a: &str, b: &str) -> std::cmp::Ordering {
    a.to_lowercase()
        .cmp(&b.to_lowercase())
        .then_with(|| b.cmp(a))
}

#[derive(Clone, Debug)]
pub struct Ranked {
    pub repo: String,
    pub kind: String,
    pub group: String,
    pub score: i64,
    pub reasons: Vec<String>,
}
impl Ranked {
    pub fn json(&self) -> Value {
        json!({"repo": self.repo, "kind": self.kind, "group": self.group, "score": self.score, "reasons": self.reasons})
    }
}

/// apps: [{repo, kind, group?, native?, audit?, sim?, simWith?, common?}]
pub fn rank(apps: &[Value], store: &str) -> Vec<Ranked> {
    let mut rows: Vec<Ranked> = apps
        .iter()
        .filter_map(|a| {
            let kind = a["kind"].as_str().unwrap_or("other");
            let ex = Extra {
                native: a["native"].as_bool().unwrap_or(false),
                sim: a["sim"].as_f64(),
                sim_with: a["simWith"].as_str().map(String::from),
                common: a["common"].as_f64(),
            };
            let r = score_app(
                kind,
                store,
                if a["audit"].is_object() {
                    Some(&a["audit"])
                } else {
                    None
                },
                &ex,
            );
            if r.score <= 0 {
                return None;
            }
            let repo = a["repo"].as_str().unwrap_or("").to_string();
            let group = a["group"]
                .as_str()
                .filter(|g| !g.is_empty())
                .unwrap_or(kind)
                .to_string();
            Some(Ranked {
                repo,
                kind: kind.into(),
                group,
                score: r.score,
                reasons: r.reasons,
            })
        })
        .collect();
    let by = |a: &Ranked, b: &Ranked| {
        b.score
            .cmp(&a.score)
            .then_with(|| locale_cmp(&a.repo, &b.repo))
    };
    rows.sort_by(by);
    let mut seen: HashMap<String, i64> = HashMap::new();
    for r in rows.iter_mut() {
        let n = {
            let e = seen.entry(r.group.clone()).or_insert(0);
            *e += 1;
            *e
        };
        if n > 3 {
            let d = ((n - 3) * 2).min(20);
            r.score -= d;
            r.reasons.push(format!(
                "-{d} asemănare cu alte {} aplicații de același fel.",
                n - 1
            ));
        }
    }
    rows.sort_by(by);
    rows
}
