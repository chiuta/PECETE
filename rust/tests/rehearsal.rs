// SPDX-License-Identifier: Apache-2.0
use pecete::rehearsal::rehearse;
use serde_json::{Value, json};

fn has(r: &Value, cat: &str, state: &str) -> bool {
    r["items"]
        .as_array()
        .unwrap()
        .iter()
        .any(|i| i["category"] == cat && i["state"] == state)
}

#[test]
fn tabel_de_scenarii() {
    let clean = json!({"name": "app", "readme": "# App\n\nO aplicație simplă care ține notițe local pe dispozitivul tău, fără cont.", "privacyUrl": "https://x.ro/p", "signed": true, "icon": "i.png", "screenshots": ["a"], "kind": "rust"});
    let mut no_pol = clean.clone();
    no_pol["privacyUrl"] = Value::Null;
    let mut med = clean.clone();
    med["readme"] =
        json!("# App\n\nAceastă aplicație vindecă durerea de cap și tratează boli, garantat.");
    let mut trk = clean.clone();
    trk["trackers"] = json!(["firebase"]);
    let table: Vec<(&str, Value, &str, bool)> = vec![
        ("fără politică", no_pol, "privacy", true),
        ("medical", med, "content", true),
        ("tracker", trk, "privacy", true),
        ("curat", clean.clone(), "privacy", false),
    ];
    for (n, facts, cat, risk) in table {
        let r = rehearse(&facts, "play");
        assert!(
            r["disclaimer"]
                .as_str()
                .unwrap()
                .contains("NOT the official"),
            "{n}"
        );
        assert!(r["disclaimer"].as_str().unwrap().contains("network"), "{n}");
        assert!(has(&r, cat, "RISK") == risk, "{n}: {r}");
        assert!(
            r["items"]
                .as_array()
                .unwrap()
                .iter()
                .any(|i| i["state"] == "UNKNOWN"),
            "{n}"
        );
        for i in r["items"].as_array().unwrap() {
            assert!(
                i["why"].is_string() && i["fix"].is_string() && i["category"].is_string(),
                "{n}"
            );
        }
    }
    let r = rehearse(&clean, "play");
    assert_eq!(r["summary"]["RISK"], 0, "{r}");
}
