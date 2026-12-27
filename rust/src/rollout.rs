// SPDX-License-Identifier: Apache-2.0
//! Publicare în valuri: planificare, plafoane pe magazin, întrerupătoare și stare salvată.
//! Nu are efecte secundare în afara fișierului de stare; apelantul execută acțiunile returnate.
use crate::score::{locale_cmp, rank};
use crate::util::*;
use serde_json::{Map, Value, json};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::path::{Path, PathBuf};

pub fn default_limits() -> Value {
    json!({
    "winget": {"perDay": 3, "perWeek": 10, "maxInReview": 10, "observeDays": 3},
    "msstore": {"perDay": 2, "perWeek": 8, "maxInReview": 8, "observeDays": 4},
    "play": {"perDay": 1, "perWeek": 4, "maxInReview": 4, "observeDays": 8},
    "appstore": {"perDay": 1, "perWeek": 2, "maxInReview": 2, "observeDays": 8},
    "altstore": {"perDay": 10, "perWeek": 50, "maxInReview": 99, "observeDays": 1},
    "extensions": {"perDay": 2, "perWeek": 6, "maxInReview": 6, "observeDays": 4},
    "snap": {"perDay": 3, "perWeek": 12, "maxInReview": 12, "observeDays": 2},
    "flathub": {"perDay": 1, "perWeek": 2, "maxInReview": 3, "observeDays": 7},
    "fdroid": {"perDay": 1, "perWeek": 2, "maxInReview": 4, "observeDays": 10},
    "izzy": {"perDay": 1, "perWeek": 3, "maxInReview": 5, "observeDays": 5},
    "galaxy": {"perDay": 1, "perWeek": 3, "maxInReview": 4, "observeDays": 14},
    "huawei": {"perDay": 1, "perWeek": 3, "maxInReview": 4, "observeDays": 7},
    "itch": {"perDay": 5, "perWeek": 25, "maxInReview": 99, "observeDays": 1}})
}

pub fn default_settings() -> Value {
    json!({
    "globalPerDay": 6, "firstWave": 3, "growth": 2, "maxWave": 24, "groupPerWeek": 3, "workdays": [1, 2, 3, 4],
    "rejectPauseDays": 7, "maxRejectsGlobal30d": 6, "limits": default_limits(), "tz": default_tz()})
}

/// Setările utilizatorului peste cele implicite; „limits” se combină pe magazin.
pub fn merge_settings(user: &Value) -> Value {
    let mut s = default_settings();
    if let Some(u) = user.as_object() {
        for (k, v) in u {
            if k == "limits" {
                continue;
            }
            if !v.is_null() {
                s[k] = v.clone();
            }
        }
    }
    if let Some(l) = user["limits"].as_object() {
        for (k, v) in l {
            s["limits"][k] = v.clone();
        }
    }
    s
}
fn si(s: &Value, k: &str) -> i64 {
    s[k].as_i64()
        .unwrap_or_else(|| default_settings()[k].as_i64().unwrap_or(0))
}
fn lim(s: &Value, id: &str, k: &str, def: i64) -> i64 {
    s["limits"][id][k].as_i64().unwrap_or(def)
}
fn workdays(s: &Value) -> Vec<u32> {
    s["workdays"]
        .as_array()
        .map(|a| {
            a.iter()
                .filter_map(|x| x.as_u64().map(|n| n as u32))
                .collect()
        })
        .unwrap_or_else(|| vec![1, 2, 3, 4])
}

/// Ce magazine se potrivesc implicit fiecărui tip; Play și App Store pentru HTML cer confirmare.
pub fn stores_for(kind: &str, native: bool) -> Vec<&'static str> {
    let mut b: Vec<&'static str> = match kind {
        "html" => vec!["itch"],
        "rust" => vec!["winget", "msstore", "snap", "flathub", "itch"],
        "android" => vec!["play", "fdroid", "izzy", "galaxy", "huawei"],
        "ios" => vec!["altstore", "appstore"],
        "extension" => vec!["extensions"],
        "node" => vec!["snap", "winget"],
        _ => vec!["itch"],
    };
    if native && kind == "html" {
        b.extend(["msstore", "play", "appstore"]);
    }
    b
}

fn week_start(s: &str) -> String {
    week_key(s)
}

/// apps: [{repo, kind, group?, native?, priority?, ready?, audit?}] → programul proiectat.
pub fn build_plan(apps: &[Value], start_day: &str, user_settings: &Value) -> Value {
    let s = merge_settings(user_settings);
    let wd = workdays(&s);
    let mut ordered: Vec<&Value> = apps.iter().collect();
    ordered.sort_by(|a, b| {
        let rd = |x: &Value| {
            if x["ready"].as_bool().unwrap_or(false) {
                1
            } else {
                0
            }
        };
        rd(b)
            .cmp(&rd(a))
            .then_with(|| {
                b["priority"]
                    .as_f64()
                    .unwrap_or(0.0)
                    .partial_cmp(&a["priority"].as_f64().unwrap_or(0.0))
                    .unwrap_or(std::cmp::Ordering::Equal)
            })
            .then_with(|| {
                locale_cmp(
                    a["repo"].as_str().unwrap_or(""),
                    b["repo"].as_str().unwrap_or(""),
                )
            })
    });
    // cozi pe magazin, în ordinea de inserare a magazinelor
    let mut order: Vec<String> = vec![];
    let mut queues: HashMap<String, Vec<(String, String)>> = HashMap::new();
    for a in &ordered {
        let kind = a["kind"].as_str().unwrap_or("other");
        let group = a["group"]
            .as_str()
            .filter(|g| !g.is_empty())
            .unwrap_or(kind)
            .to_string();
        for st in stores_for(kind, a["native"].as_bool().unwrap_or(false)) {
            if !queues.contains_key(st) {
                order.push(st.to_string());
            }
            queues
                .entry(st.to_string())
                .or_default()
                .push((a["repo"].as_str().unwrap_or("").to_string(), group.clone()));
        }
    }
    let mut scores: HashMap<String, HashMap<String, i64>> = HashMap::new();
    for id in &order {
        let q = &queues[id];
        let in_q: HashSet<&str> = q.iter().map(|x| x.0.as_str()).collect();
        let sub: Vec<Value> = apps
            .iter()
            .filter(|a| in_q.contains(a["repo"].as_str().unwrap_or("")))
            .cloned()
            .collect();
        let r = rank(&sub, id);
        let pos: HashMap<&str, usize> = r
            .iter()
            .enumerate()
            .map(|(i, x)| (x.repo.as_str(), i))
            .collect();
        for x in &r {
            scores
                .entry(x.repo.clone())
                .or_default()
                .insert(id.clone(), x.score);
        }
        let q = queues.get_mut(id).unwrap();
        q.sort_by_key(|x| pos.get(x.0.as_str()).copied().unwrap_or(1_000_000_000));
    }
    struct St {
        next: String,
        wave_left: i64,
        wave_size: i64,
        wave: i64,
        week_count: HashMap<String, i64>,
        group_week: HashMap<String, i64>,
    }
    let mut st: HashMap<String, St> = order
        .iter()
        .map(|id| {
            (
                id.clone(),
                St {
                    next: start_day.to_string(),
                    wave_left: si(&s, "firstWave"),
                    wave_size: si(&s, "firstWave"),
                    wave: 1,
                    week_count: HashMap::new(),
                    group_week: HashMap::new(),
                },
            )
        })
        .collect();
    let mut items: Vec<Value> = vec![];
    let mut global_day: HashMap<String, i64> = HashMap::new();
    let total: usize = queues.values().map(|q| q.len()).sum();
    let (mut day, mut guard) = (start_day.to_string(), 0);
    let growth = s["growth"].as_f64().unwrap_or(2.0);
    while items.len() < total && guard < 3000 {
        guard += 1;
        if wd.contains(&dow(&day)) {
            for id in &order {
                let s_ = st.get_mut(id).unwrap();
                let q = queues.get_mut(id).unwrap();
                let per_day = lim(&s, id, "perDay", 1);
                let per_week = lim(&s, id, "perWeek", 3);
                let observe = lim(&s, id, "observeDays", 7);
                if q.is_empty() || day < s_.next {
                    continue;
                }
                let wk = week_start(&day);
                let mut today = 0;
                while !q.is_empty()
                    && today < per_day
                    && s_.week_count.get(&wk).copied().unwrap_or(0) < per_week
                    && global_day.get(&day).copied().unwrap_or(0) < si(&s, "globalPerDay")
                    && s_.wave_left > 0
                {
                    let Some(idx) = q.iter().position(|x| {
                        s_.group_week
                            .get(&format!("{wk}|{}", x.1))
                            .copied()
                            .unwrap_or(0)
                            < si(&s, "groupPerWeek")
                    }) else {
                        break;
                    };
                    let x = q.remove(idx);
                    items.push(json!({"date": day, "store": id, "repo": x.0, "wave": s_.wave, "score": scores.get(&x.0).and_then(|m| m.get(id)).map(|v| json!(v)).unwrap_or(Value::Null)}));
                    today += 1;
                    *s_.week_count.entry(wk.clone()).or_insert(0) += 1;
                    *s_.group_week.entry(format!("{wk}|{}", x.1)).or_insert(0) += 1;
                    *global_day.entry(day.clone()).or_insert(0) += 1;
                    s_.wave_left -= 1;
                }
                if s_.wave_left == 0 && !q.is_empty() {
                    s_.wave += 1;
                    s_.wave_size =
                        ((s_.wave_size as f64 * growth).ceil() as i64).min(si(&s, "maxWave"));
                    s_.wave_left = s_.wave_size;
                    s_.next = add_days(&day, observe + 1);
                }
            }
        }
        day = add_days(&day, 1);
    }
    let mut summary: Map<String, Value> = Map::new();
    for it in &items {
        let (store, date, wave) = (
            it["store"].as_str().unwrap().to_string(),
            it["date"].as_str().unwrap().to_string(),
            it["wave"].as_i64().unwrap(),
        );
        let m = summary
            .entry(store)
            .or_insert_with(|| json!({"count": 0, "first": date, "last": date, "waves": 0}));
        m["count"] = json!(m["count"].as_i64().unwrap() + 1);
        if date.as_str() > m["last"].as_str().unwrap() {
            m["last"] = json!(date);
        }
        m["waves"] = json!(m["waves"].as_i64().unwrap().max(wave));
    }
    let end = items
        .last()
        .map(|i| i["date"].clone())
        .unwrap_or(json!(start_day));
    json!({"settings": s, "items": items, "summary": summary, "endDay": end})
}

// ---------------- stare ----------------
pub struct Rollout {
    pub path: PathBuf,
    pub halt_file: Option<PathBuf>,
    pub s: Value,
    pub on_event: Option<Box<dyn Fn(&Value) + Send>>,
}
fn key(repo: &str, store: &str) -> String {
    format!("{repo}|{store}")
}
fn empty_state() -> Value {
    json!({"plan": null, "items": {}, "events": [], "halted": false, "haltReason": ""})
}
fn dec_at(i: &Value) -> i64 {
    i["decidedAt"].as_str().and_then(parse_iso_ms).unwrap_or(0)
}

impl Rollout {
    pub fn open(path: &Path, halt_file: Option<&Path>) -> Rollout {
        let mut r = Rollout {
            path: path.into(),
            halt_file: halt_file.map(Into::into),
            s: empty_state(),
            on_event: None,
        };
        r.reload();
        r
    }
    pub fn reload(&mut self) {
        self.s = std::fs::read_to_string(&self.path)
            .ok()
            .and_then(|t| serde_json::from_str(&t).ok())
            .unwrap_or_else(empty_state);
    }
    pub fn save(&self) -> R<()> {
        write_atomic(
            &self.path,
            serde_json::to_string_pretty(&self.s)?.as_bytes(),
            true,
        )
    }
    fn items(&mut self) -> &mut Map<String, Value> {
        self.s["items"].as_object_mut().unwrap()
    }
    pub fn set_plan(&mut self, plan: &Value) -> R<()> {
        self.s["plan"] = plan.clone();
        let in_plan: HashSet<String> = plan["items"]
            .as_array()
            .unwrap()
            .iter()
            .map(|x| key(x["repo"].as_str().unwrap(), x["store"].as_str().unwrap()))
            .collect();
        for (k, it) in self.items().iter_mut() {
            if it["status"] == "queued" && !in_plan.contains(k) {
                it["status"] = json!("skipped");
                it["note"] = json!("scos din plan");
            }
        }
        for it in plan["items"].as_array().unwrap() {
            let k = key(it["repo"].as_str().unwrap(), it["store"].as_str().unwrap());
            match self.items().get_mut(&k) {
                None => {
                    self.items().insert(k, json!({"repo": it["repo"], "store": it["store"], "status": "queued", "date": it["date"], "wave": it["wave"], "score": it["score"]}));
                }
                Some(e) if e["status"] == "queued" => {
                    e["date"] = it["date"].clone();
                    e["wave"] = it["wave"].clone();
                    e["score"] = it["score"].clone();
                }
                _ => {}
            }
        }
        self.save()
    }
    pub fn event(&mut self, typ: &str, data: Value, now: i64) {
        let mut ev = json!({"t": iso_ms(now), "type": typ});
        if let Some(o) = data.as_object() {
            for (k, v) in o {
                ev[k] = v.clone();
            }
        }
        if let Some(f) = &self.on_event {
            f(&ev);
        }
        let evs = self.s["events"].as_array_mut().unwrap();
        evs.push(ev);
        if evs.len() > 2000 {
            evs.drain(0..500);
        }
    }
    pub fn kill_switch(&self) -> bool {
        self.halt_file.as_ref().map(|p| p.exists()).unwrap_or(false) || self.s["halted"] == true
    }
    pub fn halt(&mut self, on: bool, reason: &str, now: i64) -> R<()> {
        if !on {
            if let Some(p) = &self.halt_file {
                let _ = std::fs::remove_file(p);
            }
        }
        self.s["halted"] = json!(on);
        self.s["haltReason"] = json!(if on {
            if reason.is_empty() {
                "oprire manuală"
            } else {
                reason
            }
        } else {
            ""
        });
        self.event(
            if on { "halt" } else { "resume" },
            json!({"reason": reason}),
            now,
        );
        self.save()
    }
    pub fn record(
        &mut self,
        repo: &str,
        store: &str,
        outcome: &str,
        note: &str,
        now: i64,
    ) -> R<()> {
        let k = key(repo, store);
        if !self.s["items"].as_object().unwrap().contains_key(&k) {
            return err("Element necunoscut în plan.");
        }
        if ![
            "submitted",
            "in_review",
            "live",
            "rejected",
            "warning",
            "skipped",
            "queued",
            "failed",
        ]
        .contains(&outcome)
        {
            return err("Rezultat invalid.");
        }
        if outcome == "warning" {
            self.s["halted"] = json!(true);
            self.s["haltReason"] = json!(format!(
                "Avertisment de cont la {store} ({repo}). Oprit până îl rezolvi."
            ));
        }
        let it = self.s["items"][&k].as_object_mut().unwrap();
        it.insert(
            "status".into(),
            json!(if outcome == "warning" {
                "rejected"
            } else {
                outcome
            }),
        );
        it.insert(
            "note".into(),
            json!(note.chars().take(300).collect::<String>()),
        );
        if ["live", "rejected", "warning"].contains(&outcome) {
            it.insert("decidedAt".into(), json!(iso_ms(now)));
        }
        if outcome == "submitted" {
            it.insert("submittedAt".into(), json!(iso_ms(now)));
        }
        self.event(
            "record",
            json!({"repo": repo, "store": store, "outcome": outcome}),
            now,
        );
        self.save()
    }

    /// Întrerupătoare globale și pe magazin.
    pub fn health(&self, now: i64) -> Value {
        let s = if self.s["plan"]["settings"].is_object() {
            self.s["plan"]["settings"].clone()
        } else {
            default_settings()
        };
        let items: Vec<&Value> = self.s["items"].as_object().unwrap().values().collect();
        let since = |d: i64| now - d * DAY_MS;
        let (mut halted, mut reason) = (false, String::new());
        if self.kill_switch() {
            halted = true;
            reason = self.s["haltReason"]
                .as_str()
                .filter(|r| !r.is_empty())
                .unwrap_or("Întrerupătorul de urgență este activ.")
                .to_string();
        }
        let rej30 = items
            .iter()
            .filter(|i| i["status"] == "rejected" && dec_at(i) >= since(30))
            .count() as i64;
        if !halted && rej30 >= si(&s, "maxRejectsGlobal30d") {
            halted = true;
            reason = format!(
                "{rej30} respingeri în ultimele 30 de zile (limită {}).",
                si(&s, "maxRejectsGlobal30d")
            );
        }
        let mut stores = Map::new();
        let mut ids: Vec<&str> = vec![];
        for i in &items {
            let st = i["store"].as_str().unwrap_or("");
            if !ids.contains(&st) {
                ids.push(st);
            }
        }
        for id in ids {
            let mine: Vec<&&Value> = items.iter().filter(|i| i["store"] == id).collect();
            let rej14: Vec<&&&Value> = mine
                .iter()
                .filter(|i| i["status"] == "rejected" && dec_at(i) >= since(14))
                .collect();
            let decided30 = mine
                .iter()
                .filter(|i| {
                    (i["status"] == "live" || i["status"] == "rejected") && dec_at(i) >= since(30)
                })
                .count();
            let rate = if decided30 > 0 {
                mine.iter()
                    .filter(|i| i["status"] == "rejected" && dec_at(i) >= since(30))
                    .count() as f64
                    / decided30 as f64
            } else {
                0.0
            };
            let in_review = mine
                .iter()
                .filter(|i| i["status"] == "submitted" || i["status"] == "in_review")
                .count();
            let (mut paused, mut why) = (false, String::new());
            if rej14.len() >= 2 && rate >= 0.25 {
                let last = rej14.iter().map(|i| dec_at(i)).max().unwrap_or(0);
                let until = last + si(&s, "rejectPauseDays") * DAY_MS;
                if now < until {
                    paused = true;
                    why = format!(
                        "{} respingeri recente ({}% din deciziile din 30 de zile). Pauză până la {}.",
                        rej14.len(),
                        (rate * 100.0).round(),
                        iso_day(until)
                    );
                }
            }
            let fails: Vec<&Value> = {
                let f: Vec<&Value> = self.s["events"]
                    .as_array()
                    .unwrap()
                    .iter()
                    .filter(|e| e["type"] == "dispatch_failed" && e["store"] == id)
                    .collect();
                f[f.len().saturating_sub(3)..].to_vec()
            };
            if fails.len() == 3
                && fails
                    .iter()
                    .all(|e| e["t"].as_str().and_then(parse_iso_ms).unwrap_or(0) >= since(3))
            {
                paused = true;
                why = "3 erori consecutive la pornirea workflow-ului.".into();
            }
            stores.insert(id.to_string(), json!({"paused": paused, "reason": why, "inReview": in_review, "maxInReview": lim(&s, id, "maxInReview", 99), "rate": rate}));
        }
        json!({"global": {"halted": halted, "reason": reason}, "stores": stores})
    }

    /// Decide ce se poate trimite azi. Nu execută nimic.
    pub fn tick(&self, now: i64, only_auto: &HashSet<String>) -> Value {
        let s = if self.s["plan"]["settings"].is_object() {
            self.s["plan"]["settings"].clone()
        } else {
            default_settings()
        };
        let tz = s["tz"]
            .as_str()
            .map(String::from)
            .unwrap_or_else(default_tz);
        let day = local_day(now, &tz);
        let h = self.health(now);
        if self.s["plan"].is_null() {
            return json!({"day": day, "actions": [], "health": h, "note": "Nu există plan."});
        }
        if h["global"]["halted"] == true {
            return json!({"day": day, "actions": [], "health": h, "note": format!("OPRIT: {}", h["global"]["reason"].as_str().unwrap_or(""))});
        }
        let evs: Vec<&Value> = self.s["events"]
            .as_array()
            .unwrap()
            .iter()
            .filter(|e| e["type"] == "submit")
            .collect();
        let ev_day =
            |e: &Value| local_day(e["t"].as_str().and_then(parse_iso_ms).unwrap_or(0), &tz);
        let sent_today = |f: &dyn Fn(&Value) -> bool| {
            evs.iter().filter(|e| ev_day(e) == day && f(e)).count() as i64
        };
        let wk = week_start(&day);
        let sent_week = |f: &dyn Fn(&Value) -> bool| {
            evs.iter().filter(|e| ev_day(e) >= wk && f(e)).count() as i64
        };
        let global = sent_today(&|_| true);
        let mut planned: Vec<Value> = vec![];
        let mut due: Vec<&Value> = self.s["items"]
            .as_object()
            .unwrap()
            .values()
            .filter(|i| i["status"] == "queued" && i["date"].as_str().unwrap_or("") <= day.as_str())
            .collect();
        due.sort_by(|a, b| {
            a["date"]
                .as_str()
                .cmp(&b["date"].as_str())
                .then_with(|| a["wave"].as_i64().cmp(&b["wave"].as_i64()))
        });
        let (mut l_store, mut l_week, mut l_rev, mut l_group): (
            HashMap<String, i64>,
            HashMap<String, i64>,
            HashMap<String, i64>,
            HashMap<String, i64>,
        ) = Default::default();
        let mut l_global = 0i64;
        let kinds = &self.s["kinds"];
        let groups = &self.s["groups"];
        let all_items: Vec<&Value> = self.s["items"].as_object().unwrap().values().collect();
        for it in due {
            let (repo, store) = (
                it["repo"].as_str().unwrap_or(""),
                it["store"].as_str().unwrap_or(""),
            );
            let per_day = lim(&s, store, "perDay", 1);
            let per_week = lim(&s, store, "perWeek", 3);
            let max_rev = lim(&s, store, "maxInReview", 3);
            let sh = &h["stores"][store];
            let mut why = |r: &str| {
                planned.push(json!({"repo": repo, "store": store, "action": "wait", "reason": r}))
            };
            if !workdays(&s).contains(&dow(&day)) {
                why("Azi nu e zi de trimitere (luni–joi).");
                continue;
            }
            if sh["paused"] == true {
                why(&format!(
                    "Magazin în pauză: {}",
                    sh["reason"].as_str().unwrap_or("")
                ));
                continue;
            }
            let wave = it["wave"].as_i64().unwrap_or(1);
            if wave > 1 {
                let prev: Vec<&&Value> = all_items
                    .iter()
                    .filter(|x| {
                        x["store"] == store
                            && x["wave"].as_i64() == Some(wave - 1)
                            && x["status"] != "skipped"
                    })
                    .collect();
                let obs = lim(&s, store, "observeDays", 3) * DAY_MS;
                if prev.iter().any(|x| x["status"] == "queued") {
                    why("Valul anterior nu a plecat încă.");
                    continue;
                }
                if prev.iter().any(|x| x["status"] == "in_review") {
                    why("Valul anterior e în review; marchează rezultatul când îl primești.");
                    continue;
                }
                if prev.iter().any(|x| {
                    x["status"] == "submitted"
                        && match x["submittedAt"].as_str().and_then(parse_iso_ms) {
                            None => true,
                            Some(t) => now < t + obs,
                        }
                }) {
                    why("Perioadă de observare după valul anterior.");
                    continue;
                }
                if prev
                    .iter()
                    .any(|x| x["status"] == "rejected" && x["ack"] != true)
                {
                    why(
                        "Valul anterior are respingeri. Rezolvă-le, apoi apasă „Continuă după respingeri”.",
                    );
                    continue;
                }
            }
            if global + l_global >= si(&s, "globalPerDay") {
                why("Plafonul zilnic global a fost atins.");
                continue;
            }
            if sent_today(&|e| e["store"] == store) + l_store.get(store).copied().unwrap_or(0)
                >= per_day
            {
                why("Plafonul zilnic al magazinului a fost atins.");
                continue;
            }
            if sent_week(&|e| e["store"] == store) + l_week.get(store).copied().unwrap_or(0)
                >= per_week
            {
                why("Plafonul săptămânal al magazinului a fost atins.");
                continue;
            }
            if sh["inReview"].as_i64().unwrap_or(0) + l_rev.get(store).copied().unwrap_or(0)
                >= max_rev
            {
                why("Prea multe aplicații în review la acest magazin.");
                continue;
            }
            let kind = kinds[repo].as_str().unwrap_or("other");
            let gk = format!("{store}|{}", groups[repo].as_str().unwrap_or(kind));
            let n_group = sent_week(&|e| {
                format!(
                    "{}|{}",
                    e["store"].as_str().unwrap_or(""),
                    groups[e["repo"].as_str().unwrap_or("")]
                        .as_str()
                        .or(kinds[e["repo"].as_str().unwrap_or("")].as_str())
                        .unwrap_or("other")
                ) == gk
            }) + l_group.get(&gk).copied().unwrap_or(0);
            if n_group >= si(&s, "groupPerWeek") {
                why("Prea multe aplicații asemănătoare săptămâna aceasta la acest magazin.");
                continue;
            }
            let auto = only_auto.contains(store);
            planned.push(json!({"repo": repo, "store": store, "action": if auto {"dispatch"} else {"manual"}, "reason": if auto {"Pornește publicarea automată."} else {"Trimite manual astăzi, apoi marchează „trimis”."}}));
            *l_store.entry(store.into()).or_insert(0) += 1;
            *l_week.entry(store.into()).or_insert(0) += 1;
            *l_rev.entry(store.into()).or_insert(0) += 1;
            *l_group.entry(gk).or_insert(0) += 1;
            l_global += 1;
        }
        json!({"day": day, "actions": planned, "health": h, "note": ""})
    }
    pub fn ack(&mut self, store: &str) -> R<()> {
        for i in self.items().values_mut() {
            if i["store"] == store && i["status"] == "rejected" {
                i["ack"] = json!(true);
            }
        }
        self.event("ack", json!({"store": store}), now_ms());
        self.save()
    }
    pub fn mark_submitted(&mut self, repo: &str, store: &str, now: i64) -> R<()> {
        let k = key(repo, store);
        let Some(it) = self.items().get_mut(&k) else {
            return err("Element necunoscut.");
        };
        it["status"] = json!("submitted");
        it["submittedAt"] = json!(iso_ms(now));
        self.event("submit", json!({"repo": repo, "store": store}), now);
        self.save()
    }
    pub fn dispatch_failed(&mut self, repo: &str, store: &str, msg: &str, now: i64) -> R<()> {
        self.event(
            "dispatch_failed",
            json!({"repo": repo, "store": store, "msg": msg.chars().take(200).collect::<String>()}),
            now,
        );
        self.save()
    }
    pub fn progress(&self) -> Value {
        let mut c: BTreeMap<String, i64> = [
            "queued",
            "submitted",
            "in_review",
            "live",
            "rejected",
            "skipped",
            "failed",
        ]
        .iter()
        .map(|k| (k.to_string(), 0))
        .collect();
        for i in self.s["items"].as_object().unwrap().values() {
            *c.entry(i["status"].as_str().unwrap_or("").to_string())
                .or_insert(0) += 1;
        }
        let order = [
            "queued",
            "submitted",
            "in_review",
            "live",
            "rejected",
            "skipped",
            "failed",
        ];
        let mut m = Map::new();
        for k in order {
            m.insert(k.into(), json!(c.remove(k).unwrap_or(0)));
        }
        for (k, v) in c {
            m.insert(k, json!(v));
        }
        Value::Object(m)
    }
}

/// Rulează decizia de azi. `run_workflow(repo, șablon) -> (ok, mesaj)`. Doar magazinele din `auto` (au workflow) pornesc singure.
pub fn execute_tick(
    r: &mut Rollout,
    auto: &BTreeMap<String, Vec<String>>,
    run_workflow: &mut dyn FnMut(&str, &str) -> (bool, String),
    execute: bool,
    now: i64,
) -> Value {
    r.reload();
    let only: HashSet<String> = auto.keys().cloned().collect();
    let mut t = r.tick(now, &only);
    let mut out = vec![];
    for a in t["actions"].as_array().cloned().unwrap_or_default() {
        if a["action"] != "dispatch" || !execute {
            out.push(a);
            continue;
        }
        let (repo, store) = (
            a["repo"].as_str().unwrap_or("").to_string(),
            a["store"].as_str().unwrap_or("").to_string(),
        );
        let (mut ok_all, mut msg) = (true, String::new());
        for tpl in auto.get(&store).cloned().unwrap_or_default() {
            let (ok, m) = run_workflow(&repo, &tpl);
            if !ok {
                ok_all = false;
                msg = if m.is_empty() { "eroare".into() } else { m };
                break;
            }
        }
        let mut a2 = a.clone();
        if ok_all {
            let _ = r.mark_submitted(&repo, &store, now);
            a2["action"] = json!("dispatched");
        } else {
            let _ = r.dispatch_failed(&repo, &store, &msg, now);
            a2["action"] = json!("failed");
            a2["reason"] = json!(msg);
        }
        out.push(a2);
    }
    t["actions"] = json!(out);
    t
}

/// Citește rezultatul real al workflow-urilor pornite. `get_runs(repo, șablon) -> [{status, conclusion, createdAt}]`.
pub fn reconcile(
    r: &mut Rollout,
    get_runs: &mut dyn FnMut(&str, &str) -> Vec<Value>,
    workflows_of: &dyn Fn(&str) -> Vec<String>,
    now: i64,
) -> Value {
    r.reload();
    let (mut ok, mut failed, mut pending) = (0, 0, 0);
    let keys: Vec<String> = r.s["items"].as_object().unwrap().keys().cloned().collect();
    for k in keys {
        let it = r.s["items"][&k].clone();
        if it["status"] != "submitted" || it["workflowOk"] == true {
            continue;
        }
        let tpls = workflows_of(it["store"].as_str().unwrap_or(""));
        if tpls.is_empty() {
            continue;
        }
        let (mut is_pending, mut bad): (bool, Option<String>) = (false, None);
        let since = it["submittedAt"]
            .as_str()
            .and_then(parse_iso_ms)
            .unwrap_or(0)
            - 120_000;
        for t in &tpls {
            let mut runs: Vec<Value> = get_runs(it["repo"].as_str().unwrap_or(""), t)
                .into_iter()
                .filter(|x| x["createdAt"].as_str().and_then(parse_iso_ms).unwrap_or(0) >= since)
                .collect();
            runs.sort_by_key(|x| {
                std::cmp::Reverse(x["createdAt"].as_str().and_then(parse_iso_ms).unwrap_or(0))
            });
            match runs.first() {
                Some(run) if run["status"] == "completed" => {
                    if run["conclusion"] != "success" {
                        bad = Some(format!(
                            "{t}: {}",
                            run["conclusion"].as_str().unwrap_or("null")
                        ));
                    }
                }
                _ => {
                    is_pending = true;
                }
            }
        }
        if let Some(b) = bad {
            let note = format!("workflow eșuat ({b})");
            let e = r.s["items"][&k].as_object_mut().unwrap();
            e.insert("status".into(), json!("failed"));
            e.insert("note".into(), json!(note));
            e.insert("decidedAt".into(), json!(iso_ms(now)));
            r.event(
                "dispatch_failed",
                json!({"repo": it["repo"], "store": it["store"], "msg": note}),
                now,
            );
            failed += 1;
        } else if is_pending {
            pending += 1;
        } else {
            let e = r.s["items"][&k].as_object_mut().unwrap();
            e.insert("workflowOk".into(), json!(true));
            e.insert(
                "note".into(),
                json!("workflow reușit; așteaptă decizia magazinului"),
            );
            ok += 1;
        }
    }
    let _ = r.save();
    json!({"ok": ok, "failed": failed, "pending": pending})
}
