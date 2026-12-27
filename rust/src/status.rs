// SPDX-License-Identifier: Apache-2.0
//! Citește starea aplicațiilor din magazine: verificări publice (fără chei) și verificări cu credențiale
//! (JWT ES256/RS256, chei din secretele GitHub, niciodată din interfață). Stările: live | in_review | rejected | unknown.
//! „unknown" nu schimbă nimic în plan. Port al `status.mjs`.
use crate::crypto::b64url;
use crate::net;
use crate::rollout::Rollout;
use crate::util::*;
use rsa::pkcs8::DecodePrivateKey as _;
use rsa::signature::{SignatureEncoding, Signer};
use serde_json::{Map, Value, json};

fn sv(v: &Value) -> &str {
    v.as_str().unwrap_or("")
}
pub fn enc(s: &str) -> String {
    s.bytes()
        .map(|b| {
            if b.is_ascii_alphanumeric() || b"-_.!~*'()".contains(&b) {
                (b as char).to_string()
            } else {
                format!("%{b:02X}")
            }
        })
        .collect()
}
fn r(state: &str, raw: impl ToString, note: &str) -> Value {
    json!({"state": state, "raw": raw.to_string(), "note": note})
}
fn u(note: &str) -> Value {
    r("unknown", "", note)
}
fn raw_of(v: &Value) -> String {
    match v {
        Value::Null => String::new(),
        Value::String(s) => s.clone(),
        o => o.to_string(),
    }
}
struct J {
    status: u16,
    j: Value,
}
fn jget(url: &str, h: &[(&str, &str)]) -> Result<J, String> {
    let x = net::get(url, h, 20, true)?;
    Ok(J {
        status: x.status,
        j: serde_json::from_str(&x.text).unwrap_or(Value::Null),
    })
}
fn jsend(m: &str, url: &str, h: &[(&str, &str)], body: &str) -> Result<J, String> {
    let x = net::send(m, url, h, body, 20)?;
    Ok(J {
        status: x.status,
        j: serde_json::from_str(&x.text).unwrap_or(Value::Null),
    })
}

pub fn apple_state(s: &str) -> Option<&'static str> {
    Some(match s {
        "READY_FOR_SALE"
        | "READY_FOR_DISTRIBUTION"
        | "ACCEPTED"
        | "PENDING_APPLE_RELEASE"
        | "PENDING_DEVELOPER_RELEASE"
        | "PREORDER_READY_FOR_SALE" => "live",
        "REJECTED" | "METADATA_REJECTED" | "INVALID_BINARY" => "rejected",
        "WAITING_FOR_REVIEW"
        | "IN_REVIEW"
        | "READY_FOR_REVIEW"
        | "PROCESSING_FOR_APP_STORE"
        | "PROCESSING_FOR_DISTRIBUTION"
        | "WAITING_FOR_EXPORT_COMPLIANCE" => "in_review",
        _ => return None,
    })
}
pub fn ms_state(s: &str) -> Option<&'static str> {
    Some(match s {
        "Published" | "Release" => "live",
        "CertificationFailed" | "ReleaseFailed" | "CommitFailed" | "PublishFailed" => "rejected",
        "Certification"
        | "PendingCertification"
        | "PendingPublication"
        | "Publishing"
        | "PendingRelease"
        | "PendingCommit"
        | "CommitStarted" => "in_review",
        _ => return None,
    })
}

fn base<'a>(b: &'a Value, k: &str, d: &'a str) -> &'a str {
    b[k].as_str().filter(|s| !s.is_empty()).unwrap_or(d)
}

/* ---------- verificări publice ---------- */
fn public(store: &str, id: &str, b: &Value) -> Option<Result<Value, String>> {
    Some((|| -> Result<Value, String> {
        Ok(match store {
            "appstore" => {
                let j = jget(
                    &format!(
                        "{}/lookup?bundleId={}",
                        base(b, "apple", "https://itunes.apple.com"),
                        enc(id)
                    ),
                    &[],
                )?
                .j;
                if j["resultCount"].as_u64().unwrap_or(0) > 0 {
                    r(
                        "live",
                        raw_of(&j["results"][0]["version"]),
                        "găsit în App Store",
                    )
                } else {
                    u("nu apare (încă) în App Store")
                }
            }
            "play" => {
                let x = net::get(
                    &format!(
                        "{}/store/apps/details?id={}&hl=en",
                        base(b, "play", "https://play.google.com"),
                        enc(id)
                    ),
                    &[],
                    20,
                    false,
                )?;
                if x.status == 200 {
                    r("live", 200, "pagina din Google Play există")
                } else {
                    u(&format!("Google Play răspunde {}", x.status))
                }
            }
            "fdroid" => {
                let x = jget(
                    &format!(
                        "{}/api/v1/packages/{}",
                        base(b, "fdroid", "https://f-droid.org"),
                        enc(id)
                    ),
                    &[],
                )?;
                if x.status == 200
                    && x.j["packageName"]
                        .as_str()
                        .map(|s| !s.is_empty())
                        .unwrap_or(false)
                {
                    r(
                        "live",
                        raw_of(
                            if x.j["suggestedVersionName"]
                                .as_str()
                                .map(|s| !s.is_empty())
                                .unwrap_or(false)
                            {
                                &x.j["suggestedVersionName"]
                            } else {
                                &x.j["suggestedVersionCode"]
                            },
                        ),
                        "în F-Droid",
                    )
                } else {
                    u("nu este (încă) în F-Droid")
                }
            }
            "izzy" => {
                let x = jget(
                    &format!(
                        "{}/fdroid/api/v1/packages/{}",
                        base(b, "izzy", "https://apt.izzysoft.de"),
                        enc(id)
                    ),
                    &[],
                )?;
                if x.status == 200
                    && x.j["packageName"]
                        .as_str()
                        .map(|s| !s.is_empty())
                        .unwrap_or(false)
                {
                    r(
                        "live",
                        raw_of(
                            if x.j["suggestedVersionName"]
                                .as_str()
                                .map(|s| !s.is_empty())
                                .unwrap_or(false)
                            {
                                &x.j["suggestedVersionName"]
                            } else {
                                &x.j["suggestedVersionCode"]
                            },
                        ),
                        "în IzzyOnDroid",
                    )
                } else {
                    u("nu este (încă) în IzzyOnDroid")
                }
            }
            "snap" => {
                let x = jget(
                    &format!(
                        "{}/v2/snaps/info/{}?fields=version",
                        base(b, "snap", "https://api.snapcraft.io"),
                        enc(id)
                    ),
                    &[("Snap-Device-Series", "16")],
                )?;
                if x.status == 200 && !x.j["snap"].is_null() && x.j["snap"] != json!(false) {
                    r(
                        "live",
                        raw_of(&x.j["channel-map"][0]["version"]),
                        "în Snap Store",
                    )
                } else {
                    u("nu este (încă) în Snap Store")
                }
            }
            "extensions" => {
                let x = jget(
                    &format!(
                        "{}/api/v5/addons/addon/{}/",
                        base(b, "amo", "https://addons.mozilla.org"),
                        enc(id)
                    ),
                    &[],
                )?;
                if x.status == 200 && x.j["slug"].as_str().map(|s| !s.is_empty()).unwrap_or(false) {
                    r(
                        "live",
                        raw_of(&x.j["current_version"]["version"]),
                        "în Firefox Add-ons",
                    )
                } else {
                    u("nu este (încă) în Firefox Add-ons")
                }
            }
            "msstore" => {
                let x = net::get(
                    &format!(
                        "{}/detail/{}",
                        base(b, "msstore", "https://apps.microsoft.com"),
                        enc(id)
                    ),
                    &[],
                    20,
                    false,
                )?;
                if x.status == 200 {
                    r("live", 200, "pagina din Microsoft Store există")
                } else {
                    u(&format!("Microsoft Store răspunde {}", x.status))
                }
            }
            _ => return Err("__none".into()),
        })
    })())
    .filter(|x| !matches!(x, Err(e) if e == "__none"))
}

/* ---------- JWT ---------- */
fn jwt_es256(header: &Value, payload: &Value, pem: &str) -> Result<String, String> {
    let data = format!(
        "{}.{}",
        b64url(header.to_string().as_bytes()),
        b64url(payload.to_string().as_bytes())
    );
    let key = p256::ecdsa::SigningKey::from_pkcs8_pem(pem)
        .map_err(|e| format!("cheie .p8 invalidă: {e}"))?;
    let sig: p256::ecdsa::Signature = key.sign(data.as_bytes());
    Ok(format!("{data}.{}", b64url(&sig.to_bytes())))
}
fn jwt_rs256(header: &Value, payload: &Value, pem: &str) -> Result<String, String> {
    let data = format!(
        "{}.{}",
        b64url(header.to_string().as_bytes()),
        b64url(payload.to_string().as_bytes())
    );
    let key =
        rsa::PrivateKey::from_pkcs8_pem(pem).map_err(|e| format!("cheie RSA invalidă: {e}"))?;
    let sk = rsa::pkcs1v15::SigningKey::<rsa::sha2::Sha256>::new(key);
    let sig = sk.sign(data.as_bytes());
    Ok(format!("{data}.{}", b64url(&sig.to_bytes())))
}
fn env_s<'a>(env: &'a Value, k: &str) -> &'a str {
    env[k].as_str().unwrap_or("")
}
fn form(pairs: &[(&str, &str)]) -> String {
    pairs
        .iter()
        .map(|(k, v)| format!("{k}={}", enc(v)))
        .collect::<Vec<_>>()
        .join("&")
}

/* ---------- verificări cu credențiale ---------- */
fn private(store: &str, id: &str, b: &Value, env: &Value) -> Option<Result<Value, String>> {
    Some((|| -> Result<Value, String> { Ok(match store {
        "appstore" => {
            if env_s(env, "ASC_KEY_ID").is_empty() || env_s(env, "ASC_ISSUER_ID").is_empty() || env_s(env, "ASC_KEY").is_empty() { return Ok(u("lipsesc secretele App Store Connect")); }
            let now = now_ms() / 1000; let tok = jwt_es256(&json!({"alg": "ES256", "kid": env_s(env, "ASC_KEY_ID"), "typ": "JWT"}), &json!({"iss": env_s(env, "ASC_ISSUER_ID"), "iat": now, "exp": now + 600, "aud": "appstoreconnect-v1"}), env_s(env, "ASC_KEY"))?;
            let auth = format!("Bearer {tok}"); let h = [("authorization", auth.as_str())]; let bs = base(b, "asc", "https://api.appstoreconnect.apple.com");
            let a = jget(&format!("{bs}/v1/apps?filter[bundleId]={}&limit=1", enc(id)), &h)?; if a.status != 200 { return Ok(u(&format!("App Store Connect: HTTP {}", a.status))); }
            let Some(app) = a.j["data"].get(0).filter(|x| !x.is_null()) else { return Ok(u("aplicația nu există în contul App Store Connect")) };
            let v = jget(&format!("{bs}/v1/apps/{}/appStoreVersions?limit=5", sv(&app["id"])), &h)?;
            let Some(cur) = v.j["data"].get(0).filter(|x| !x.is_null()) else { return Ok(u("nicio versiune trimisă")) };
            let rawv = if !sv(&cur["attributes"]["appVersionState"]).is_empty() { sv(&cur["attributes"]["appVersionState"]) } else { sv(&cur["attributes"]["appStoreState"]) };
            let ver = if sv(&cur["attributes"]["versionString"]).is_empty() { "?" } else { sv(&cur["attributes"]["versionString"]) };
            r(apple_state(rawv).unwrap_or("unknown"), rawv, &format!("versiunea {ver}")) }
        "play" => {
            let sa_s = env_s(env, "PLAY_SERVICE_ACCOUNT_JSON"); if sa_s.is_empty() { return Ok(u("lipsește secretul contului de serviciu Google Play")); }
            let Ok(sa) = serde_json::from_str::<Value>(sa_s) else { return Ok(u("PLAY_SERVICE_ACCOUNT_JSON nu este JSON valid")) };
            let now = now_ms() / 1000; let tok_url = base(b, "googleToken", "https://oauth2.googleapis.com/token");
            let asr = jwt_rs256(&json!({"alg": "RS256", "typ": "JWT"}), &json!({"iss": sa["client_email"], "scope": "https://www.googleapis.com/auth/androidpublisher", "aud": tok_url, "iat": now, "exp": now + 3000}), sv(&sa["private_key"]))?;
            let t = jsend("POST", tok_url, &[("content-type", "application/x-www-form-urlencoded")], &form(&[("grant_type", "urn:ietf:params:oauth:grant-type:jwt-bearer"), ("assertion", &asr)]).replace("assertion=", "assertion=").replace(&enc(&asr), &asr))?;
            let Some(at) = t.j["access_token"].as_str() else { return Ok(u("autentificare Google eșuată")) };
            let auth = format!("Bearer {at}"); let h = [("authorization", auth.as_str()), ("content-type", "application/json")];
            let bs = format!("{}/androidpublisher/v3/applications/{}", base(b, "playApi", "https://androidpublisher.googleapis.com"), enc(id));
            let e = jsend("POST", &format!("{bs}/edits"), &h, "{}")?; let Some(eid) = e.j["id"].as_str() else { return Ok(u(&format!("Google Play: HTTP {}", e.status))) };
            let res = (|| -> Result<Value, String> { let tr = jget(&format!("{bs}/edits/{eid}/tracks/production"), &h)?; let rel = tr.j["releases"].as_array().cloned().unwrap_or_default();
                if rel.is_empty() { return Ok(u("nicio versiune pe pista de producție")); } let st = sv(&rel[0]["status"]);
                Ok(r(if st == "completed" || st == "inProgress" { "live" } else { "unknown" }, st, if st == "draft" { "ciornă: poate fi în review sau netrimisă; Play nu expune decizia" } else { "starea versiunii din pista de producție" })) })();
            let _ = jsend("DELETE", &format!("{bs}/edits/{eid}"), &h, ""); res? }
        "msstore" => {
            if env_s(env, "MS_TENANT_ID").is_empty() || env_s(env, "MS_CLIENT_ID").is_empty() || env_s(env, "MS_CLIENT_SECRET").is_empty() { return Ok(u("lipsesc secretele Partner Center")); }
            let t = jsend("POST", &format!("{}/{}/oauth2/token", base(b, "msLogin", "https://login.microsoftonline.com"), env_s(env, "MS_TENANT_ID")), &[("content-type", "application/x-www-form-urlencoded")], &form(&[("grant_type", "client_credentials"), ("client_id", env_s(env, "MS_CLIENT_ID")), ("client_secret", env_s(env, "MS_CLIENT_SECRET")), ("resource", "https://manage.devcenter.microsoft.com")]))?;
            let Some(at) = t.j["access_token"].as_str() else { return Ok(u("autentificare Microsoft eșuată")) };
            let auth = format!("Bearer {at}"); let h = [("authorization", auth.as_str())]; let bs = format!("{}/v1.0/my/applications/{}", base(b, "msApi", "https://manage.devcenter.microsoft.com"), enc(id));
            let app = jget(&bs, &h)?; if app.status == 409 { return Ok(u("API-ul nu poate gestiona această aplicație (409): vezi Partner Center")); }
            let sid = if !sv(&app.j["pendingApplicationSubmission"]["id"]).is_empty() { sv(&app.j["pendingApplicationSubmission"]["id"]) } else { sv(&app.j["lastPublishedApplicationSubmission"]["id"]) };
            if sid.is_empty() { return Ok(u("nicio trimitere găsită")); }
            let s = jget(&format!("{bs}/submissions/{sid}/status"), &h)?; let rawv = sv(&s.j["status"]); let pending = !sv(&app.j["pendingApplicationSubmission"]["id"]).is_empty();
            let errs: Vec<&str> = s.j["statusDetails"]["errors"].as_array().map(|a| a.iter().map(|x| sv(&x["details"])).collect()).unwrap_or_default();
            let tail = if errs.is_empty() { String::new() } else { format!(": {}", errs.join("; ").chars().take(200).collect::<String>()) };
            r(ms_state(rawv).unwrap_or("unknown"), rawv, &format!("{}{tail}", if pending { "trimitere în curs" } else { "ultima trimitere publicată" })) }
        "huawei" => {
            if env_s(env, "HUAWEI_CLIENT_ID").is_empty() || env_s(env, "HUAWEI_CLIENT_SECRET").is_empty() { return Ok(u("lipsesc secretele AppGallery Connect")); }
            let bs = base(b, "huawei", "https://connect-api.cloud.huawei.com");
            let t = jsend("POST", &format!("{bs}/api/oauth2/v1/token"), &[("content-type", "application/json")], &json!({"grant_type": "client_credentials", "client_id": env_s(env, "HUAWEI_CLIENT_ID"), "client_secret": env_s(env, "HUAWEI_CLIENT_SECRET")}).to_string())?;
            let Some(at) = t.j["access_token"].as_str() else { return Ok(u("autentificare Huawei eșuată")) };
            let auth = format!("Bearer {at}"); let x = jget(&format!("{bs}/api/publish/v2/app-info?appId={}", enc(id)), &[("authorization", auth.as_str()), ("client_id", env_s(env, "HUAWEI_CLIENT_ID"))])?;
            let rs = &x.j["appInfo"]["releaseState"]; if rs.is_null() { u("răspuns Huawei fără releaseState") } else { r("unknown", raw_of(rs), &format!("releaseState={} (cod Huawei, neinterpretat: verifică în consolă)", raw_of(rs))) } }
        _ => return Err("__none".into()) }) })()).filter(|x| !matches!(x, Err(e) if e == "__none"))
}

/// ids: {store: id}; mode: public|private|both. Returnează {store: {state,raw,note,source}}.
pub fn check_all(ids: &Value, mode: &str, env: &Value, bases: &Value) -> Value {
    let mut out = Map::new();
    for (store, id) in ids.as_object().cloned().unwrap_or_default() {
        let id = match &id {
            Value::String(s) => s.clone(),
            Value::Null => continue,
            o => o.to_string(),
        };
        if id.is_empty() {
            continue;
        }
        let mut tries: Vec<(&str, Option<Result<Value, String>>)> = vec![];
        if mode != "private" {
            if let Some(x) = public(&store, &id, bases) {
                tries.push(("public", Some(x)));
            }
        }
        if mode != "public" {
            if let Some(x) = private(&store, &id, bases, env) {
                tries.push(("private", Some(x)));
            }
        }
        for (src, res) in tries {
            let mut v = match res.unwrap() {
                Ok(v) => v,
                Err(e) => u(&format!(
                    "eroare: {}",
                    e.chars().take(120).collect::<String>()
                )),
            };
            let done = v["state"] != "unknown";
            v["source"] = json!(src);
            out.insert(store.clone(), v);
            if done {
                break;
            }
        }
        if !out.contains_key(&store) {
            let mut v = u("magazin fără citire automată");
            v["source"] = json!("none");
            out.insert(store.clone(), v);
        }
    }
    Value::Object(out)
}
/// Aplică rezultatele într-un plan: doar înainte (submitted→in_review→live/rejected); nu atinge nimic marcat manual ca rezolvat.
pub fn apply_to_rollout(ro: &mut Rollout, repo: &str, results: &Value, now: i64) -> Vec<Value> {
    let mut changed = vec![];
    for (store, rs) in results.as_object().cloned().unwrap_or_default() {
        let it = ro.s["items"].as_object().and_then(|m| {
            m.values()
                .find(|i| {
                    sv(&i["repo"]).to_lowercase() == repo.to_lowercase() && sv(&i["store"]) == store
                })
                .cloned()
        });
        let Some(it) = it else { continue };
        let st = sv(&it["status"]);
        if st != "submitted" && st != "in_review" {
            continue;
        }
        let s = sv(&rs["state"]);
        if s == "unknown" || s == st || (s == "in_review" && st == "in_review") {
            continue;
        }
        let raw = if sv(&rs["raw"]).is_empty() {
            sv(&rs["note"])
        } else {
            sv(&rs["raw"])
        };
        let note: String = format!("citit automat ({}): {raw}", sv(&rs["source"]))
            .chars()
            .take(200)
            .collect();
        if ro.record(sv(&it["repo"]), &store, s, &note, now).is_ok() {
            changed.push(json!({"store": store, "to": s}));
        }
    }
    changed
}
