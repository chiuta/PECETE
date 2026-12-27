// SPDX-License-Identifier: Apache-2.0
//! REPETIȚIE: simulare locală de respingere într-un magazin. Combină doar semnale existente
//! (quality, score, similarity, dash). Nu trimite nimic, nu folosește rețeaua.
use crate::{dash, quality, score, similarity};
use serde_json::{Value, json};

pub const DISCLAIMER: &str = "Heuristic rehearsal only: these checks are NOT the official store rules and cannot predict a store decision. Nothing is submitted and nothing is sent over the network. UNKNOWN means the item cannot be checked statically; verify it by hand in the store console. / Repetiție euristică: regulile NU sunt regulile oficiale ale magazinelor. Nu se trimite nimic și nu se folosește rețeaua.";

fn truthy(v: &Value) -> bool {
    match v {
        Value::Null => false,
        Value::Bool(b) => *b,
        Value::Number(n) => n.as_f64().unwrap_or(0.0) != 0.0,
        Value::String(s) => !s.is_empty(),
        Value::Array(a) => !a.is_empty(),
        Value::Object(o) => !o.is_empty(),
    }
}
fn it(store: &str, id: &str, cat: &str, state: &str, title: &str, why: &str, fix: &str) -> Value {
    json!({"id": id, "store": store, "category": cat, "state": state, "title": title, "why": why, "fix": fix})
}
fn is_big(store: &str) -> bool {
    ["play", "appstore", "msstore", "galaxy", "huawei"].contains(&store)
}

/// `facts`: faptele auditului, sau întregul audit ({facts, findings}).
pub fn rehearse(facts: &Value, store: &str) -> Value {
    let (f, findings) = if facts["facts"].is_object() {
        (&facts["facts"], facts["findings"].clone())
    } else {
        (facts, facts["findings"].clone())
    };
    let name = f["name"].as_str().unwrap_or("app");
    let mut v: Vec<Value> = vec![];

    // privacy
    let has_policy = truthy(&f["privacyUrl"]) || truthy(&f["privacyPolicy"]);
    v.push(if has_policy { it(store, "privacy-policy", "privacy", "PASS", "Privacy policy URL present", "Stores require a public privacy policy link.", "Keep the URL reachable.") }
        else if is_big(store) { it(store, "privacy-policy", "privacy", "RISK", "No privacy policy URL in the audit facts", "Play, App Store and Microsoft Store reject listings without a reachable privacy policy.", "Generate one with the policy tool and host it publicly, then add privacyUrl.") }
        else { it(store, "privacy-policy", "privacy", "RISK", "No privacy policy URL in the audit facts", "Most stores expect a privacy policy even for apps that collect nothing.", "Publish a short policy and record its URL.") });
    let trk = truthy(&f["trackers"]);
    v.push(if trk { it(store, "trackers", "privacy", "RISK", "Tracker or analytics components detected", "Undeclared trackers are a leading cause of data-safety rejections.", "Remove them, or declare the exact data and purpose in the policy and data-safety form.") }
        else { it(store, "trackers", "privacy", "PASS", "No trackers detected", "Stores compare declared data use with what the package contains.", "Re-run the audit after dependency changes.") });
    let ds = quality::data_safety(f);
    let ds_flags: Vec<String> = ds
        .iter()
        .filter(|(_, a)| {
            a.starts_with("DA")
                || a.starts_with("Verifică")
                || a.contains("declară")
                || a.contains("justificare")
        })
        .map(|(q, _)| q.clone())
        .collect();
    v.push(if ds_flags.is_empty() {
        it(
            store,
            "data-safety-answers",
            "privacy",
            "UNKNOWN",
            "Data-safety form answers cannot be verified",
            "The store form must match real behaviour; only you can confirm it.",
            "Fill the form from the generated data-safety hints and double-check by hand.",
        )
    } else {
        it(
            store,
            "data-safety-answers",
            "privacy",
            "RISK",
            &format!(
                "Data-safety items need a declaration: {}",
                ds_flags.join("; ")
            ),
            "Mismatch between the declared and the detected behaviour triggers rejection.",
            "Declare each listed item exactly in the store form and in the privacy policy.",
        )
    });
    let perms: Vec<&str> = f["permissions"]
        .as_array()
        .map(|a| a.iter().filter_map(|x| x.as_str()).collect())
        .unwrap_or_default();
    let sens: Vec<&&str> = perms
        .iter()
        .filter(|p| {
            [
                "SMS",
                "CALL_LOG",
                "CONTACTS",
                "LOCATION",
                "RECORD_AUDIO",
                "CAMERA",
            ]
            .iter()
            .any(|k| p.contains(k))
        })
        .collect();
    v.push(if sens.is_empty() {
        it(
            store,
            "sensitive-permissions",
            "privacy",
            "PASS",
            "No sensitive permissions found",
            "Sensitive permissions need a justification and often a declaration form.",
            "Request only what a feature needs.",
        )
    } else {
        it(
            store,
            "sensitive-permissions",
            "privacy",
            "RISK",
            &format!(
                "Sensitive permissions requested: {}",
                sens.iter().map(|s| **s).collect::<Vec<_>>().join(", ")
            ),
            "Each sensitive permission is reviewed against the app's core purpose.",
            "Drop unneeded permissions or prepare a written justification.",
        )
    });

    // metadata + content from the listing text
    let listing = quality::listing_of(name, f);
    let text = if f["listing"].is_object() {
        f["listing"].clone()
    } else {
        listing.clone()
    };
    let scan = quality::scan_text(&text);
    let mut content_risk = false;
    let mut meta_risk = false;
    for x in scan["findings"].as_array().cloned().unwrap_or_default() {
        let stores = x["stores"].as_array().cloned().unwrap_or_default();
        if !stores.is_empty() && !stores.iter().any(|s| s == store) {
            continue;
        }
        let sev = x["sev"].as_str().unwrap_or("");
        if sev == "minor" && !is_big(store) {
            continue;
        }
        let id = x["id"].as_str().unwrap_or("");
        let cat = if [
            "medical",
            "disclaimer",
            "child",
            "finance",
            "prediction",
            "guarantee",
        ]
        .contains(&id)
        {
            "content"
        } else {
            "metadata"
        };
        if cat == "content" {
            content_risk = true
        } else {
            meta_risk = true
        }
        v.push(it(
            store,
            &format!("listing-{id}"),
            cat,
            "RISK",
            &format!(
                "Listing text flagged: {} ({})",
                id,
                x["match"].as_str().unwrap_or("")
            ),
            x["why"].as_str().unwrap_or(""),
            x["suggest"].as_str().unwrap_or(""),
        ));
    }
    if !content_risk {
        v.push(it(
            store,
            "listing-content",
            "content",
            "PASS",
            "No risky claims found in the listing text",
            "Medical, guarantee or prediction claims are rejected often.",
            "Re-scan after editing the text.",
        ));
    }
    if !meta_risk {
        v.push(it(
            store,
            "listing-metadata",
            "metadata",
            "PASS",
            "No metadata rule triggered",
            "Keyword stuffing, platform names and superlatives are rejected.",
            "Re-scan after editing the text.",
        ));
    }
    let lim = quality::limits();
    let l = &lim[if lim[store].is_object() {
        store
    } else {
        "generic"
    }];
    let (t, s) = (
        text["title"].as_str().unwrap_or("").chars().count() as u64,
        text["short"].as_str().unwrap_or("").chars().count() as u64,
    );
    let (lt, ls) = (
        l["name"].as_u64().unwrap_or(50),
        l["short"]
            .as_u64()
            .or(l["subtitle"].as_u64())
            .unwrap_or(120),
    );
    v.push(if t > lt || s > ls {
        it(
            store,
            "length-limits",
            "metadata",
            "RISK",
            &format!("Title {t}/{lt} or short text {s}/{ls} over the limit"),
            "Store consoles refuse over-long fields.",
            "Shorten the text to the limits.",
        )
    } else {
        it(
            store,
            "length-limits",
            "metadata",
            "PASS",
            "Title and short text within limits",
            "Store consoles refuse over-long fields.",
            "Keep within limits when editing.",
        )
    });
    v.push(if truthy(&f["icon"]) && truthy(&f["screenshots"]) {
        it(
            store,
            "assets",
            "metadata",
            "PASS",
            "Icon and screenshots listed",
            "Missing or wrongly sized graphics block submission.",
            "Check sizes in the store console.",
        )
    } else {
        it(
            store,
            "assets",
            "metadata",
            "UNKNOWN",
            "Icon and screenshots not listed in the facts",
            "Graphic requirements differ per store and are not checked statically.",
            "Prepare them to the console's exact sizes.",
        )
    });

    // minimum functionality
    let kind = f["kind"].as_str().unwrap_or("other");
    let native = truthy(&f["native"])
        || f["readme"]
            .as_str()
            .map(|r| !similarity::native_signals(r).is_empty())
            .unwrap_or(false);
    v.push(if kind == "html" && !native && is_big(store) { it(store, "min-functionality", "minimum-functionality", "RISK", "Web content repackaged without native features", "Apple 4.2 and Google spam policy reject apps that are only a wrapped website.", "Add genuinely native features (offline storage, files, sensors, notifications) and describe them.") }
        else if kind == "html" && !is_big(store) { it(store, "min-functionality", "minimum-functionality", "UNKNOWN", "Native-feature depth not checkable", "Reviewers judge usefulness by hand.", "Describe unique functionality in the listing.") }
        else { it(store, "min-functionality", "minimum-functionality", "PASS", "No wrapper-only pattern detected", "Minimum-functionality rules target thin apps.", "Keep the feature set clear in the listing.") });
    if let Some(sim) = f["similarity"].as_f64() {
        let r = similarity::risk_level(sim);
        v.push(if sim >= 0.4 {
            it(
                store,
                "similarity",
                "minimum-functionality",
                "RISK",
                &format!(
                    "Similarity {}% with {} (level {r})",
                    (sim * 100.0).round(),
                    f["similarWith"].as_str().unwrap_or("another app")
                ),
                "Near-duplicate apps are rejected as spam (Apple 4.3, Google repetitive content).",
                "Differentiate the app or publish it as one combined app.",
            )
        } else {
            it(
                store,
                "similarity",
                "minimum-functionality",
                "PASS",
                &format!("Similarity level {r}"),
                "Duplicate detection runs in store review.",
                "Re-check after adding sibling apps.",
            )
        });
    } else {
        v.push(it(
            store,
            "similarity",
            "minimum-functionality",
            "UNKNOWN",
            "No similarity data in the facts",
            "Near-duplicate rejection depends on other apps you published.",
            "Run the similarity comparison across your apps first.",
        ));
    }

    // stability
    v.push(it(
        store,
        "crash-free",
        "stability",
        "UNKNOWN",
        "Crashes and freezes cannot be checked statically",
        "Reviewers install and launch the build on real devices.",
        "Test a clean install on a real device before submitting.",
    ));
    if let Some(sdk) = f["targetSdk"].as_u64() {
        if store == "play" {
            v.push(if sdk < 34 {
                it(
                    store,
                    "target-sdk",
                    "stability",
                    "RISK",
                    &format!("targetSdk {sdk} may be below Google Play's current requirement"),
                    "Play blocks uploads that target an outdated API level.",
                    "Raise targetSdk to the level Play currently requires.",
                )
            } else {
                it(
                    store,
                    "target-sdk",
                    "stability",
                    "PASS",
                    &format!("targetSdk {sdk}"),
                    "Play requires a recent target level.",
                    "Re-check each year.",
                )
            });
        }
    }

    // signing
    v.push(match f["signed"].as_bool() {
        Some(true) => it(
            store,
            "signing",
            "signing",
            "PASS",
            "Package is signed",
            "Unsigned packages are refused or show SmartScreen/Gatekeeper warnings.",
            "Keep the key backed up.",
        ),
        Some(false) => it(
            store,
            "signing",
            "signing",
            "RISK",
            "Package is not signed",
            "Unsigned packages are refused or show SmartScreen/Gatekeeper warnings.",
            "Sign the build with the signing tool before submitting.",
        ),
        None => it(
            store,
            "signing",
            "signing",
            "UNKNOWN",
            "Signing state not in the facts",
            "Each store has its own signing and notarization rules.",
            "Verify the signature and store-specific requirements by hand.",
        ),
    });

    // past rejection notes, categorized by dash
    for n in f["rejections"].as_array().cloned().unwrap_or_default() {
        let note = n.as_str().unwrap_or("");
        if note.is_empty() {
            continue;
        }
        let c = match dash::categorize(note) {
            "confidențialitate" => "privacy",
            "metadate" => "metadata",
            "funcționalitate minimă / duplicat" => "minimum-functionality",
            "stabilitate" => "stability",
            "semnare / pachet" => "signing",
            _ => "content",
        };
        v.push(it(
            store,
            "past-rejection",
            c,
            "RISK",
            &format!("Earlier rejection note: {note}"),
            "A repeated rejection reason is rejected faster the second time.",
            "Resolve the cited point and say so in the resubmission notes.",
        ));
    }

    let est = score::score_app(
        kind,
        store,
        Some(&json!({"findings": if findings.is_array() { findings } else { json!([]) }})),
        &score::Extra {
            native,
            sim: f["similarity"].as_f64(),
            sim_with: f["similarWith"].as_str().map(String::from),
            common: f["common"].as_f64(),
        },
    );
    let count = |s: &str| v.iter().filter(|x| x["state"] == s).count();
    json!({"store": store, "app": name, "disclaimer": DISCLAIMER, "summary": {"PASS": count("PASS"), "RISK": count("RISK"), "UNKNOWN": count("UNKNOWN")}, "estimate": {"score": est.score, "reasons": est.reasons, "note": "heuristic, not a probability"}, "items": v})
}
