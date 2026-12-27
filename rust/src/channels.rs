// SPDX-License-Identifier: Apache-2.0
//! Canale de distribuție independente de magazine (Scoop, Homebrew, AUR, Obtainium, AltStore): generează fișierele
//! din versiunile GitHub. Port al `channels.mjs`; intrarea `app` are aceeași formă ca în Node.
use crate::quality::rxj;
use crate::util::*;
use serde_json::{Value, json};

fn sv(v: &Value) -> &str {
    v.as_str().unwrap_or("")
}
fn lc(s: &str) -> String {
    s.to_lowercase()
}
fn name_of(a: &Value) -> String {
    let n = sv(&a["name"]);
    if n.is_empty() {
        sv(&a["repo"]).split('/').nth(1).unwrap_or("").to_string()
    } else {
        n.to_string()
    }
}
fn slug(a: &Value) -> String {
    let l = lc(&name_of(a));
    rxj(r"^-|-$", false)
        .replace_all(&rxj(r"[^a-z0-9]+", false).replace_all(&l, "-"), "")
        .to_string()
}
fn ver(a: &Value) -> String {
    let t = if a["tag"].is_null() || sv(&a["tag"]).is_empty() {
        "0"
    } else {
        sv(&a["tag"])
    };
    rxj(r"^v", true).replace(t, "").to_string()
}
fn owner(a: &Value) -> String {
    sv(&a["repo"]).split('/').next().unwrap_or("").to_string()
}
fn pick(a: &Value, re: &str) -> Option<Value> {
    let r = rxj(re, true);
    let skip = rxj(r"\.(sig|sigstore\.json)$|SHA256SUMS|PECETE", true);
    a["assets"]
        .as_array()?
        .iter()
        .find(|x| {
            let n = sv(&x["name"]);
            r.is_match(n).unwrap_or(false) && !skip.is_match(n).unwrap_or(false)
        })
        .cloned()
}
fn sum(a: &Value, f: &Value) -> String {
    sv(&a["sums"][sv(&f["name"])]).to_string()
}
fn pretty(v: &Value) -> String {
    format!("{}\n", serde_json::to_string_pretty(v).unwrap())
}
fn orx<'a>(a: &'a str, b: &'a str) -> &'a str {
    if a.is_empty() { b } else { a }
}
fn homepage(a: &Value) -> String {
    orx(
        sv(&a["homepage"]),
        &format!("https://github.com/{}", sv(&a["repo"])),
    )
    .to_string()
}
fn license(a: &Value) -> String {
    orx(sv(&a["license"]), "Apache-2.0").to_string()
}
fn trunc(s: &str, n: usize) -> String {
    s.chars().take(n).collect()
}

pub fn channels() -> Value {
    json!([
        {"id": "obtainium", "name": "Obtainium (Android, direct din GitHub)", "kinds": ["android"], "needs": "un APK în versiune"},
        {"id": "scoop", "name": "Scoop (Windows)", "kinds": ["rust", "node", "other"], "needs": "un .exe, .msi sau .zip pentru Windows în versiune"},
        {"id": "homebrew", "name": "Homebrew Cask (macOS)", "kinds": ["rust", "node", "other"], "needs": "un .dmg sau .zip pentru macOS în versiune"},
        {"id": "aur", "name": "AUR (Arch Linux)", "kinds": ["rust", "node", "other"], "needs": "un .tar.gz sau AppImage pentru Linux în versiune"},
        {"id": "altstore", "name": "Sursă AltStore / SideStore (iOS)", "kinds": ["ios"], "needs": "un .ipa în versiune"},
        {"id": "fdroid-repo", "name": "Depozit F-Droid propriu (GitHub Pages)", "kinds": ["android"], "needs": "APK-uri în versiuni și cheie de depozit"},
        {"id": "mirror", "name": "Oglindă a codului (Codeberg / GitLab)", "kinds": ["*"], "needs": "un cont și un jeton de acces la oglindă"},
        {"id": "site", "name": "Pagină proprie de descărcări", "kinds": ["*"], "needs": "o versiune publicată (pasul 9)"},
        {"id": "github", "name": "Versiuni GitHub semnate (PECETE)", "kinds": ["*"], "needs": "semnarea instalată (pasul 3)"},
    ])
}

pub fn scoop(a: &Value) -> Option<Value> {
    let f = pick(
        a,
        r"(win|windows|x64|amd64)[^/]*\.(zip|exe|msi)$|\.(exe|msi)$",
    )
    .or_else(|| pick(a, r"\.zip$"))?;
    let v = ver(a);
    let tag = sv(&a["tag"]);
    let url = sv(&f["url"])
        .replacen(tag, "$version", 1)
        .replacen(&v, "$version", 1);
    let mut m = json!({"version": v, "description": trunc(orx(sv(&a["desc"]), &name_of(a)), 200), "homepage": homepage(a), "license": license(a),
        "architecture": {"64bit": {"url": f["url"], "hash": sum(a, &f)}}, "checkver": "github", "autoupdate": {"architecture": {"64bit": {"url": url}}}});
    if rxj(r"\.exe$", true)
        .is_match(sv(&f["name"]))
        .unwrap_or(false)
    {
        m["bin"] = f["name"].clone();
    }
    Some(
        json!({"file": format!("bucket/{}.json", slug(a)), "content": pretty(&m), "missingHash": sum(a, &f).is_empty()}),
    )
}
pub fn homebrew(a: &Value) -> Option<Value> {
    let f = pick(a, r"(mac|darwin|osx|universal)[^/]*\.(dmg|zip)$|\.dmg$")?;
    let n = name_of(a);
    let v = ver(a);
    let sha = sum(a, &f);
    let desc = trunc(&orx(sv(&a["desc"]), &n).replace('"', "'"), 120);
    let content = format!(
        "cask \"{}\" do\n  version \"{v}\"\n  sha256 \"{}\"\n\n  url \"{}\"\n  name \"{n}\"\n  desc \"{desc}\"\n  homepage \"{}\"\n\n  app \"{n}.app\"\nend\n",
        slug(a),
        if sha.is_empty() {
            "COMPLETEAZA_SHA256"
        } else {
            &sha
        },
        sv(&f["url"]).replacen(&v, "#{version}", 1),
        homepage(a)
    );
    Some(
        json!({"file": format!("Casks/{}.rb", slug(a)), "missingHash": sha.is_empty(), "warn": "Numele pachetului .app este presupus; corectează linia „app”.", "content": content}),
    )
}
pub fn aur(a: &Value) -> Option<Value> {
    let f = pick(
        a,
        r"(linux|x86_64|amd64)[^/]*\.(tar\.gz|tgz|appimage)$|\.appimage$",
    )?;
    let n = slug(a);
    let v = ver(a);
    let is_app = rxj(r"appimage$", true)
        .is_match(sv(&f["name"]))
        .unwrap_or(false);
    let sha = sum(a, &f);
    let install = if is_app {
        format!(
            "  install -Dm755 \"$srcdir/{}\" \"$pkgdir/usr/bin/{n}\"",
            sv(&f["name"])
        )
    } else {
        format!("  install -Dm755 \"$srcdir/{n}\" \"$pkgdir/usr/bin/{n}\"")
    };
    let content = format!(
        "# Maintainer: {}\npkgname={n}-bin\npkgver={}\npkgrel=1\npkgdesc=\"{}\"\narch=('x86_64')\nurl=\"{}\"\nlicense=('{}')\nprovides=('{n}')\nconflicts=('{n}')\nsource=(\"{}\")\nsha256sums=('{}')\n\npackage() {{\n{install}\n}}\n",
        owner(a),
        v.replace('-', "_"),
        trunc(&orx(sv(&a["desc"]), &name_of(a)).replace('"', "'"), 100),
        homepage(a),
        license(a),
        sv(&f["url"]).replacen(&v, "${pkgver}", 1),
        if sha.is_empty() { "SKIP" } else { &sha }
    );
    Some(
        json!({"file": format!("{n}-bin/PKGBUILD"), "missingHash": sha.is_empty(), "content": content, "warn": if is_app { "" } else { "Verifică numele executabilului din arhivă în funcția package()." }}),
    )
}
pub fn obtainium(apps: &[Value]) -> Value {
    let list: Vec<Value> = apps.iter().filter(|a| pick(a, r"\.apk$").is_some()).map(|a| {
        let id = if sv(&a["pkg"]).is_empty() { format!("{}.{}", lc(&owner(a)), slug(a).replace('-', "")) } else { sv(&a["pkg"]).to_string() };
        json!({"id": id, "url": format!("https://github.com/{}", sv(&a["repo"])), "author": owner(a), "name": name_of(a), "preferredApkIndex": 0,
            "additionalSettings": "{\"includePrereleases\":false,\"fallbackToOlderReleases\":true,\"verifyLatestTag\":false,\"trackOnly\":false}", "categories": []}) }).collect();
    let n = list.len();
    json!({"file": "obtainium-import.json", "content": pretty(&json!({"apps": list})), "count": n, "warn": "Identificatorul pachetului (id) este presupus dacă nu l-ai dat; Obtainium îl corectează după prima verificare."})
}
pub fn altstore(apps: &[Value], name: &str, identifier: Option<&str>) -> Value {
    let items: Vec<Value> = apps.iter().filter_map(|a| { let f = pick(a, r"\.ipa$")?;
        let bid = if sv(&a["pkg"]).is_empty() { format!("{}.{}", lc(&owner(a)), slug(a).replace('-', "")) } else { sv(&a["pkg"]).to_string() };
        let date = if sv(&a["date"]).is_empty() { iso_day(now_ms()) } else { sv(&a["date"]).to_string() };
        Some(json!({"name": name_of(a), "bundleIdentifier": bid, "developerName": owner(a), "subtitle": trunc(sv(&a["desc"]), 60), "localizedDescription": orx(sv(&a["desc"]), &name_of(a)), "iconURL": sv(&a["iconUrl"]), "tintColor": "#c8394f", "screenshotURLs": [],
            "versions": [{"version": ver(a), "date": date, "downloadURL": f["url"], "size": f["size"].as_u64().unwrap_or(0), "localizedDescription": format!("Versiunea {}", ver(a)), "minOSVersion": "15.0"}]})) }).collect();
    let n = items.len();
    json!({"file": "altstore-source.json", "content": pretty(&json!({"name": name, "identifier": identifier.unwrap_or("ro.chiuta.sursa"), "sourceURL": "", "apps": items, "news": []})), "count": n})
}
/// `configured`: {repo: {canal: bool}}
pub fn coverage(apps: &[Value], configured: &Value) -> Vec<Value> {
    apps.iter().map(|a| {
        let has = |id: &str| -> Option<bool> { match id { "obtainium" => Some(pick(a, r"\.apk$").is_some()), "scoop" => Some(scoop(a).is_some()), "homebrew" => Some(homebrew(a).is_some()), "aur" => Some(aur(a).is_some()), "altstore" => Some(pick(a, r"\.ipa$").is_some()), _ => None } };
        let ch: Vec<Value> = channels().as_array().unwrap().iter().map(|c| { let id = sv(&c["id"]);
            let ok: Value = match has(id) { Some(b) => json!(b), None => match id { "github" => json!(a["assets"].as_array().map(|l| l.iter().any(|x| rxj(r"SHA256SUMS\.sig$", false).is_match(sv(&x["name"])).unwrap_or(false))).unwrap_or(false)), "site" => json!(!sv(&a["tag"]).is_empty()), _ => Value::Null } };
            json!({"id": id, "possible": ok, "configured": configured[sv(&a["repo"])][id].as_bool().unwrap_or(false)}) }).collect();
        let independent = ch.iter().filter(|c| c["possible"] == true && c["id"] != "mirror").count();
        json!({"repo": a["repo"], "tag": a["tag"], "channels": ch, "independent": independent, "risk": if independent >= 2 { "acoperit" } else if independent == 1 { "un singur canal" } else { "doar magazine" }})
    }).collect()
}
