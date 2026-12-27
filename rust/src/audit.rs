// SPDX-License-Identifier: Apache-2.0
//! Audit PECETE: verifică o aplicație înainte de publicare și poate adăuga fișiere lipsă (doar adiții sigure).
use crate::util::*;
use fancy_regex::Regex;
use serde_json::{Value, json};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

const SKIP: [&str; 9] = [
    ".git",
    "node_modules",
    "target",
    "build",
    "dist",
    ".gradle",
    ".idea",
    "Pods",
    "vendor",
];
const TEXT: [&str; 20] = [
    ".html", ".htm", ".js", ".mjs", ".ts", ".json", ".toml", ".gradle", ".kts", ".xml", ".kt",
    ".java", ".rs", ".md", ".yml", ".yaml", ".plist", ".swift", ".css", ".txt",
];

fn rx(p: &str) -> Regex {
    Regex::new(p).expect("regex intern invalid")
}
fn is(re: &Regex, s: &str) -> bool {
    re.is_match(s).unwrap_or(false)
}

fn walk(dir: &Path, out: &mut Vec<PathBuf>, depth: usize) {
    if depth > 8 || out.len() > 4000 {
        return;
    }
    let Ok(rd) = std::fs::read_dir(dir) else {
        return;
    };
    let mut ents: Vec<_> = rd.flatten().collect();
    ents.sort_by_key(|e| e.file_name());
    for e in ents {
        let name = e.file_name().to_string_lossy().to_string();
        if SKIP.contains(&name.as_str()) {
            continue;
        }
        let Ok(ft) = e.file_type() else { continue };
        if ft.is_symlink() {
            continue;
        } // nu urmăm legături simbolice: pot arăta în afara depozitului
        if ft.is_dir() {
            walk(&e.path(), out, depth + 1);
        } else {
            out.push(e.path());
        }
    }
}
fn read(p: &Path, max: usize) -> String {
    match std::fs::read(p) {
        Ok(b) => String::from_utf8_lossy(&b[..b.len().min(max * 4)])
            .chars()
            .take(max)
            .collect(),
        Err(_) => String::new(),
    }
}

#[derive(Clone, Debug)]
pub struct Finding {
    pub id: String,
    pub sev: &'static str,
    pub stores: Vec<&'static str>,
    pub msg: String,
    pub fix: Option<&'static str>,
}
impl Finding {
    pub fn json(&self) -> Value {
        let mut v = json!({"id": self.id, "sev": self.sev, "stores": self.stores, "msg": self.msg});
        if let Some(f) = self.fix {
            v["fix"] = json!(f);
        }
        v
    }
}

pub struct Audit {
    pub kind: Vec<&'static str>,
    pub findings: Vec<Finding>,
    pub files: usize,
    pub facts: Value,
}
impl Audit {
    pub fn json(&self) -> Value {
        json!({"kind": self.kind, "findings": self.findings.iter().map(|f| f.json()).collect::<Vec<_>>(), "files": self.files, "facts": self.facts})
    }
}

pub fn audit(root: &Path) -> Audit {
    let mut files = vec![];
    walk(root, &mut files, 0);
    let names: Vec<String> = files
        .iter()
        .map(|f| {
            f.strip_prefix(root)
                .unwrap_or(f)
                .to_string_lossy()
                .replace('\\', "/")
        })
        .collect();
    let any = |re: &Regex| names.iter().any(|n| is(re, n));
    let mut text: Vec<(String, String)> = vec![];
    let mut budget: i64 = 24_000_000;
    for (f, n) in files.iter().zip(&names) {
        let ext = f
            .extension()
            .map(|e| format!(".{}", e.to_string_lossy().to_lowercase()))
            .unwrap_or_default();
        let base = f
            .file_name()
            .map(|b| b.to_string_lossy().to_string())
            .unwrap_or_default();
        if budget > 0
            && (TEXT.contains(&ext.as_str())
                || base.starts_with('.')
                || [".cfg", ".properties"].contains(&ext.as_str()))
        {
            let t = read(f, 400_000);
            budget -= t.chars().count() as i64;
            text.push((n.clone(), t));
        }
    }
    let tget = |p: &str| text.iter().find(|(n, _)| n == p).map(|(_, t)| t.as_str());
    let joined = |re: &Regex| {
        text.iter()
            .filter(|(p, _)| is(re, p))
            .map(|(_, t)| t.as_str())
            .collect::<Vec<_>>()
            .join("\n")
    };

    // ---------- tipuri ----------
    let has = |s: &str| {
        let r = rx(s);
        names.iter().any(|n| is(&r, n))
    };
    let manifest_json = rx(r#"(^|/)manifest\.json$"#);
    let mv = rx(r#""manifest_version""#);
    let mut kind: Vec<&'static str> = vec![];
    let rust = has(r"(^|/)Cargo\.toml$");
    if rust {
        kind.push("rust");
    }
    if has(r"(^|/)(build\.gradle(\.kts)?|AndroidManifest\.xml)$") {
        kind.push("android");
    }
    if has(r"\.(xcodeproj|xcworkspace)/") || has(r"Info\.plist$") {
        kind.push("ios");
    }
    let extension = names
        .iter()
        .any(|n| is(&manifest_json, n) && is(&mv, &read(&root.join(n), 20000)));
    if extension {
        kind.push("extension");
    }
    if has(r"\.html?$") && !rust {
        kind.push("html");
    }
    if has(r"(^|/)package\.json$") {
        kind.push("node");
    }
    let k = |s: &str| kind.contains(&s);

    let mut f: Vec<Finding> = vec![];
    let mut add = |id: &str,
                   sev: &'static str,
                   stores: &[&'static str],
                   msg: String,
                   fix: Option<&'static str>| {
        f.push(Finding {
            id: id.into(),
            sev,
            stores: stores.to_vec(),
            msg,
            fix,
        })
    };

    let secret_file = rx(
        r"(?i)(^|/)(\.env(\..+)?|id_(rsa|dsa|ecdsa|ed25519)|.+\.(pem|key|p12|pfx|jks|keystore|ppk|kdbx))$",
    );
    let secret_ok = rx(r"(?i)\.(pub|example|sample)$");
    for n in &names {
        if is(&secret_file, n) && !is(&secret_ok, n) {
            add(
                &format!("fisier-secret:{n}"),
                "blocant",
                &["*"],
                format!(
                    "Fișier care arată a cheie sau secret în depozit: {n}. Scoate-l din depozit și din istoric, apoi rotește cheia."
                ),
                None,
            );
        }
    }

    // ---------- generale ----------
    let pol: [&'static str; 8] = [
        "play", "appstore", "msstore", "galaxy", "huawei", "chrome", "edge", "firefox",
    ];
    if !any(&rx(r"(?i)^(LICENSE|LICENCE|COPYING)(\.\w+)?$")) {
        add("licenta", "blocant", &["fdroid", "flathub", "izzy", "snap", "winget"], "Lipsește fișierul LICENSE. F-Droid, Flathub și IzzyOnDroid cer o licență liberă explicită; winget și Snap o cer în metadate.".into(), None);
    }
    if !any(&rx(r"(?i)^README(\.\w+)?$")) {
        add(
            "readme",
            "avertisment",
            &["*"],
            "Lipsește README. Magazinele și utilizatorii au nevoie de o descriere a aplicației."
                .into(),
            None,
        );
    }
    if !any(&rx(r"(^|/)(PRIVACY|privacy)(-policy)?\.(md|html|txt)$")) && !any(&rx(r"(?i)privacy")) {
        add("confidentialitate", "blocant", &pol, "Nu există o politică de confidențialitate. Google Play, App Store, Microsoft Store, Samsung, Huawei și magazinele de extensii cer un URL public.".into(), Some("privacy"));
    }
    let secrets: Vec<(Regex, &str)> = vec![
        (
            rx(r"-----BEGIN (RSA |EC |OPENSSH |PGP )?PRIVATE KEY-----"),
            "cheie privată",
        ),
        (rx(r"\bAKIA[0-9A-Z]{16}\b"), "cheie AWS"),
        (rx(r"\bgh[pousr]_[A-Za-z0-9]{30,}\b"), "token GitHub"),
        (rx(r"\bAIza[0-9A-Za-z_\-]{35}\b"), "cheie API Google"),
        (rx(r"\bxox[baprs]-[A-Za-z0-9-]{10,}\b"), "token Slack"),
    ];
    let privacy_p = rx(r"(?i)PRIVACY");
    for (p, t) in &text {
        if t.contains("CIORNĂ generată de PECETE") && is(&privacy_p, p) {
            add("privacy-ciorna", "blocant", &pol, "PRIVACY.md este încă ciorna generată de PECETE. Completează-o cu datele reale și șterge nota de ciornă.".into(), None);
        }
        for (re, what) in &secrets {
            if is(re, t) {
                add(
                    &format!("secret:{p}"),
                    "blocant",
                    &["*"],
                    format!(
                        "Posibil secret în cod ({what}) în {p}. Rotește-l și scoate-l din istoric înainte de publicare."
                    ),
                    None,
                );
                break;
            }
        }
    }
    if !any(&rx(r"^\.gitignore$")) {
        add(
            "gitignore",
            "sugestie",
            &["*"],
            "Lipsește .gitignore.".into(),
            None,
        );
    }

    // ---------- Android ----------
    if k("android") {
        let gradle = joined(&rx(r"\.gradle(\.kts)?$"));
        let manifests = joined(&rx(r"AndroidManifest\.xml$"));
        if is(
            &rx(
                r"(?i)com\.google\.firebase|com\.google\.android\.gms|play-services|com\.google\.android\.play|crashlytics",
            ),
            &gradle,
        ) {
            add("gms", "blocant", &["fdroid", "izzy", "huawei"], "Dependențe Google (Firebase, Play Services) găsite. F-Droid le respinge; Huawei nu are Google Mobile Services, iar aplicația cere adaptare la HMS.".into(), None);
        }
        match rx(r"targetSdk(?:Version)?\s*[=(]?\s*(\d+)").captures(gradle.as_str()).ok().flatten() {
            None => add("targetsdk", "avertisment", &["play"], "Nu am găsit targetSdk în fișierele Gradle. Google Play cere un nivel API țintă recent; verifică cerința actuală în Play Console.".into(), None),
            Some(c) if c[1].parse::<u32>().unwrap_or(0) < 35 => add("targetsdk-vechi", "blocant", &["play"], format!("targetSdk este {}. Google Play cere un nivel țintă recent; urcă-l la cel cerut în prezent (verifică în Play Console) și testează.", &c[1]), None),
            _ => {} }
        if !gradle.contains("versionCode") {
            add("versioncode", "avertisment", &["play", "fdroid", "galaxy", "huawei"], "Nu am găsit versionCode. Magazinele resping un versionCode neschimbat; F-Droid îl citește pentru actualizări.".into(), None);
        }
        if !any(&rx(
            r"(^|/)fastlane/metadata/android/[^/]+/(title|short_description|full_description)\.txt$",
        )) {
            add("fastlane", "avertisment", &["fdroid", "izzy", "play", "galaxy"], "Lipsesc metadatele fastlane (titlu, descriere scurtă și lungă). F-Droid le citește din depozit.".into(), Some("fastlane"));
        }
        if !any(&rx(r"fastlane/metadata/android/[^/]+/images/icon\.png$")) {
            add(
                "icoana",
                "avertisment",
                &["fdroid", "play"],
                "Lipsește pictograma în fastlane/metadata/android/*/images/icon.png.".into(),
                None,
            );
        }
        if !manifests.contains("android:allowBackup") && !manifests.is_empty() {
            add("allowbackup", "sugestie", &["play"], "AndroidManifest nu setează explicit android:allowBackup; decide dacă datele aplicației pot fi salvate în cloud.".into(), None);
        }
        if is(&rx(r#"usesCleartextTraffic\s*=\s*"true""#), &manifests) {
            add(
                "cleartext",
                "avertisment",
                &["play"],
                "usesCleartextTraffic=\"true\": trafic HTTP necriptat permis. Folosește HTTPS."
                    .into(),
                None,
            );
        }
        if is(
            &rx(
                r"REQUEST_INSTALL_PACKAGES|MANAGE_EXTERNAL_STORAGE|QUERY_ALL_PACKAGES|READ_SMS|READ_CALL_LOG",
            ),
            &manifests,
        ) {
            add("permisiuni-sensibile", "avertisment", &["play"], "Permisiuni sensibile în manifest (de exemplu MANAGE_EXTERNAL_STORAGE, QUERY_ALL_PACKAGES, SMS). Google Play cere un formular de justificare și le respinge adesea.".into(), None);
        }
        if is(&rx(r#"android:debuggable\s*=\s*"true""#), &manifests) {
            add(
                "debuggable",
                "blocant",
                &["*"],
                "android:debuggable=\"true\" în manifest.".into(),
                None,
            );
        }
    }

    // ---------- Rust ----------
    if rust {
        let cargo = tget("Cargo.toml")
            .map(|s| s.to_string())
            .or_else(|| {
                text.iter()
                    .find(|(p, _)| is(&rx(r"(^|/)Cargo\.toml$"), p))
                    .map(|(_, t)| t.clone())
            })
            .unwrap_or_default();
        for key in ["description", "license", "repository", "version"] {
            if !is(&rx(&format!(r"(?m)^\s*{key}\s*=")), &cargo) {
                add(
                    &format!("cargo-{key}"),
                    "avertisment",
                    &["winget", "snap", "flathub"],
                    format!(
                        "Cargo.toml nu are „{key}”; pachetele pentru winget, Snap și Flathub îl folosesc."
                    ),
                    None,
                );
            }
        }
        if !any(&rx(r"(^|/)Cargo\.lock$")) {
            add("cargo-lock", "avertisment", &["flathub", "fdroid"], "Cargo.lock nu e în depozit; construcțiile reproductibile (Flathub, distribuții) îl cer pentru aplicații.".into(), None);
        }
        if !any(&rx(r"(?i)(^|/)(icon|logo)[^/]*\.(png|svg|ico)$")) {
            add(
                "icoana-desktop",
                "avertisment",
                &["msstore", "flathub", "snap", "winget"],
                "Nu am găsit o pictogramă (icon.png/svg/ico) pentru pachetele desktop.".into(),
                None,
            );
        }
        if !any(&rx(r"\.(desktop|metainfo\.xml|appdata\.xml)$")) {
            add("metainfo", "sugestie", &["flathub", "snap"], "Lipsește fișierul .desktop sau metainfo.xml, cerut de Flathub și util pentru Snap.".into(), None);
        }
        if is(&rx(r"\bunsafe\s*\{"), &joined(&rx(r"\.rs$"))) {
            add(
                "unsafe",
                "sugestie",
                &["*"],
                "Cod `unsafe` în sursă: documentează și limitează blocurile.".into(),
                None,
            );
        }
    }

    // ---------- HTML ----------
    if k("html") {
        let htmls: Vec<&(String, String)> = text
            .iter()
            .filter(|(p, _)| is(&rx(r"\.html?$"), p))
            .collect();
        let main = htmls
            .iter()
            .find(|(p, _)| is(&rx(r"(^|/)index\.html$"), p))
            .or(htmls.first());
        if let Some((mp, t)) = main {
            if !is(&rx(r#"(?i)<meta[^>]{1,400}name=["']viewport["']"#), t) {
                add(
                    "viewport",
                    "avertisment",
                    &["pwabuilder", "msstore", "play"],
                    format!("{mp} nu are meta viewport; aplicația nu va arăta bine pe telefon."),
                    None,
                );
            }
            if !is(&rx(r"(?i)<html[^>]{1,400}lang="), t) {
                add(
                    "lang",
                    "sugestie",
                    &["*"],
                    format!("{mp} nu declară limba în <html lang>."),
                    None,
                );
            }
            if !is(&rx(r"(?i)<title>[^<]+</title>"), t) {
                add(
                    "title",
                    "avertisment",
                    &["*"],
                    format!("{mp} nu are <title>."),
                    None,
                );
            }
            let ext_re = rx(
                r#"(?i)<(?:script|link|img)[^>]{1,400}(?:src|href)=["'](https?:)?//(?!localhost)([^"']+)["']"#,
            );
            let mut ext: Vec<String> = vec![];
            for c in ext_re.captures_iter(t.as_str()).flatten() {
                let h = c[2].split('/').next().unwrap_or("").to_string();
                if !ext.contains(&h) {
                    ext.push(h);
                }
            }
            ext.truncate(8);
            if !ext.is_empty() {
                add(
                    "resurse-externe",
                    "avertisment",
                    &["*"],
                    format!(
                        "Resurse încărcate de pe servere externe ({}). Aplicațiile „single-file, offline” nu ar trebui să depindă de rețea; încorporează-le.",
                        ext.join(", ")
                    ),
                    None,
                );
            }
            if is(&tracker_re(), t) {
                add("tracker", "blocant", &["fdroid", "izzy", "play", "appstore"], "Cod de urmărire găsit (analytics/telemetrie). Declară-l în politica de confidențialitate sau scoate-l; F-Droid îl respinge.".into(), None);
            }
        }
        if !any(&rx(r"(^|/)(manifest\.webmanifest|manifest\.json)$")) {
            add("webmanifest", "avertisment", &["pwabuilder", "msstore", "play"], "Lipsește manifestul web. PWABuilder cere un manifest valid și un URL public HTTPS.".into(), Some("webmanifest"));
        }
        if !any(&rx(r"(^|/)(sw|service-worker)\.js$")) {
            add(
                "service-worker",
                "sugestie",
                &["pwabuilder"],
                "Nu există service worker; aplicația nu funcționează offline ca PWA.".into(),
                None,
            );
        }
    }

    // ---------- Extensii ----------
    if extension {
        let mp = names
            .iter()
            .find(|n| is(&manifest_json, n) && tget(n).map(|t| is(&mv, t)).unwrap_or(false))
            .cloned()
            .unwrap_or_default();
        let m: Value = match serde_json::from_str(tget(&mp).unwrap_or("{}")) {
            Ok(v) => v,
            Err(_) => {
                add(
                    "manifest-invalid",
                    "blocant",
                    &["chrome", "firefox", "edge"],
                    format!("{mp} nu este JSON valid."),
                    None,
                );
                json!({})
            }
        };
        if m["manifest_version"]
            .as_f64()
            .map(|v| v < 3.0)
            .unwrap_or(false)
        {
            add(
                "mv3",
                "blocant",
                &["chrome", "edge"],
                "manifest_version este 2; Chrome și Edge cer Manifest V3.".into(),
                None,
            );
        }
        let truthy = |v: &Value| !(v.is_null() || v == "" || v == 0 || v == false);
        for key in ["name", "version", "description"] {
            if !truthy(&m[key]) {
                add(
                    &format!("ext-{key}"),
                    "blocant",
                    &["chrome", "firefox", "edge"],
                    format!("manifest.json nu are „{key}”."),
                    None,
                );
            }
        }
        if !truthy(&m["icons"]["128"]) {
            add(
                "ext-icoane",
                "avertisment",
                &["chrome", "firefox", "edge"],
                "manifest.json nu are pictograma de 128 px.".into(),
                None,
            );
        }
        let perms: Vec<String> = ["permissions", "host_permissions"]
            .iter()
            .flat_map(|k| m[*k].as_array().cloned().unwrap_or_default())
            .filter_map(|v| v.as_str().map(String::from))
            .collect();
        if perms.iter().any(|p| is(&rx(r"<all_urls>|\*://\*/\*"), p)) {
            add("ext-permisiuni", "avertisment", &["chrome", "firefox", "edge"], "Permisiuni foarte largi (<all_urls>). Magazinele cer justificare și prelungesc revizuirea; restrânge dacă se poate.".into(), None);
        }
        if !truthy(&m["browser_specific_settings"]["gecko"]["id"]) {
            add("gecko-id", "avertisment", &["firefox"], "Lipsește browser_specific_settings.gecko.id, cerut de Firefox Add-ons pentru actualizări.".into(), None);
        }
        let js = joined(&rx(r"\.(js|mjs|html)$"));
        if is(&rx(r"\beval\s*\(|new Function\s*\("), &js) {
            add(
                "ext-eval",
                "blocant",
                &["chrome", "firefox", "edge"],
                "eval() sau new Function() în cod; magazinele resping codul executat dinamic."
                    .into(),
                None,
            );
        }
        if is(&rx(r#"(?i)<script[^>]{1,400}src=["']https?://"#), &js) {
            add("ext-cod-remote", "blocant", &["chrome", "firefox", "edge"], "Script încărcat de la un server extern; Manifest V3 interzice codul găzduit de la distanță.".into(), None);
        }
    }

    // ---------- iOS ----------
    if k("ios") {
        if !any(&rx(r"PrivacyInfo\.xcprivacy$")) {
            add(
                "privacy-manifest",
                "blocant",
                &["appstore"],
                "Lipsește PrivacyInfo.xcprivacy; App Store cere un manifest de confidențialitate."
                    .into(),
                None,
            );
        }
        if !any(&rx(r"\.(xcassets)/")) {
            add(
                "ios-icoane",
                "avertisment",
                &["appstore"],
                "Nu am găsit un catalog de active (xcassets) cu pictograma aplicației.".into(),
                None,
            );
        }
    }

    // ---------- Node ----------
    if k("node") && !extension {
        let pj: Value =
            serde_json::from_str(tget("package.json").unwrap_or("{}")).unwrap_or(json!({}));
        let truthy = |v: &Value| !(v.is_null() || v == "" || v == 0 || v == false);
        for key in ["name", "version", "license", "description"] {
            if !pj["name"].is_null() && !truthy(&pj[key]) {
                add(
                    &format!("npm-{key}"),
                    "avertisment",
                    &["snap", "winget"],
                    format!("package.json nu are „{key}”."),
                    None,
                );
            }
        }
        if !any(&rx(
            r"(^|/)(package-lock\.json|pnpm-lock\.yaml|yarn\.lock)$",
        )) {
            add(
                "lockfile",
                "avertisment",
                &["*"],
                "Nu există fișier lock; construcțiile nu sunt reproductibile.".into(),
                None,
            );
        }
        if let Some(e) = pj["engines"]["node"].as_str() {
            if !is(&rx(r"24|25|26|>=\s*2[4-9]"), e) {
                add(
                    "node-vechi",
                    "sugestie",
                    &["*"],
                    format!("engines.node = {e}; proiectele tale folosesc Node 24 sau mai nou."),
                    None,
                );
            }
        }
    }

    // ---------- CI și semnare ----------
    if !any(&rx(r"^\.github/workflows/.+\.ya?ml$")) {
        add(
            "ci",
            "sugestie",
            &["*"],
            "Nu există workflow-uri GitHub Actions. PECETE le adaugă la pasul 3.".into(),
            None,
        );
    }
    if !any(&rx(r"^\.github/workflows/pecete-sign\.ya?ml$")) {
        add(
            "pecete-sign",
            "sugestie",
            &["*"],
            "Semnarea PECETE nu e instalată în acest depozit.".into(),
            None,
        );
    }

    // ---------- fapte pentru kiturile de trimitere ----------
    let mf = joined(&rx(r"AndroidManifest\.xml$"));
    let web: String = joined(&rx(r"\.(html?|js|mjs)$"))
        .chars()
        .take(3_000_000)
        .collect();
    let gradle_all = joined(&rx(r"\.gradle"));
    let native: String = joined(&rx(r"\.(kt|java|rs|swift)$"))
        .chars()
        .take(2_000_000)
        .collect();
    let readme = text
        .iter()
        .find(|(p, _)| is(&rx(r"(?i)(^|/)README(\.\w+)?$"), p))
        .map(|(_, t)| t.chars().take(20000).collect::<String>())
        .unwrap_or_default();
    let perm_re = rx(r#"uses-permission[^>]{0,200}android:name="([^"]{1,120})""#);
    let permissions: Vec<String> = perm_re
        .captures_iter(mf.as_str())
        .flatten()
        .map(|c| c[1].replace("android.permission.", ""))
        .take(40)
        .collect();
    let host_re = rx(r"(?i)https?://([a-z0-9.-]{3,60})");
    let host_skip = rx(r"^(localhost|127\.|www\.w3\.org|schema\.org)");
    let mut hosts: BTreeSet<String> = BTreeSet::new();
    let mut order: Vec<String> = vec![];
    for c in host_re.captures_iter(web.as_str()).flatten() {
        let h = c[1].to_lowercase();
        if hosts.insert(h.clone()) {
            order.push(h);
        }
    }
    let hosts: Vec<String> = order
        .into_iter()
        .filter(|h| !is(&host_skip, h))
        .take(30)
        .collect();
    let trackers = is(&tracker_re(), &web)
        || is(
            &rx(
                r"(?i)com\.google\.firebase[.:](firebase-)?analytics|firebase-analytics|crashlytics|play-services-ads|com\.facebook\.android|sentry-android|io\.sentry:|appsflyer|amplitude",
            ),
            &format!("{mf}\n{gradle_all}"),
        );
    let net_src = format!("{web}{native}");
    let network = mf.contains("android.permission.INTERNET")
        || is(
            &rx(r"(?i)\b(retrofit2?|okhttp3?|volley|ktor)\b|package:dio/"),
            &format!("{gradle_all}\n{net_src}"),
        )
        || is(
            &rx(
                r"\bfetch\s*\(|XMLHttpRequest|WebSocket|HttpURLConnection|OkHttp|reqwest|URLSession",
            ),
            &net_src,
        );
    let facts = json!({"permissions": permissions, "externalHosts": hosts, "trackers": trackers, "network": network, "readme": readme});
    Audit {
        kind,
        findings: f,
        files: files.len(),
        facts,
    }
}
fn tracker_re() -> Regex {
    rx(
        r"(?i)(google-analytics\.com|googletagmanager\.com|connect\.facebook\.net|hotjar\.com|segment\.com/analytics|mixpanel\.com|sentry\.io|doubleclick\.net|crashlytics)",
    )
}

fn sev_rank(s: &str) -> u8 {
    match s {
        "blocant" => 0,
        "avertisment" => 1,
        _ => 2,
    }
}
pub fn report(name: &str, res: &Audit) -> String {
    let mut f: Vec<&Finding> = res.findings.iter().collect();
    f.sort_by_key(|x| sev_rank(x.sev));
    let c = |s: &str| f.iter().filter(|x| x.sev == s).count();
    let kinds = if res.kind.is_empty() {
        "necunoscut".to_string()
    } else {
        res.kind.join(", ")
    };
    let mut md = format!(
        "# Audit PECETE: {name}\n\nTip detectat: {kinds} · {} fișiere verificate\n\n",
        res.files
    );
    md += &format!(
        "Blocante: {} · Avertismente: {} · Sugestii: {}\n\n",
        c("blocant"),
        c("avertisment"),
        c("sugestie")
    );
    if f.is_empty() {
        return md
            + "Nicio problemă găsită de verificările automate. Asta nu înlocuiește o revizuire a codului.\n";
    }
    for (sev, title) in [
        ("blocant", "Blocante"),
        ("avertisment", "Avertismente"),
        ("sugestie", "Sugestii"),
    ] {
        let g: Vec<_> = f.iter().filter(|x| x.sev == sev).collect();
        if g.is_empty() {
            continue;
        }
        md += &format!("## {title}\n\n");
        for x in g {
            md += &format!(
                "- {} (magazine: {}){}\n",
                x.msg,
                x.stores.join(", "),
                if x.fix.is_some() {
                    " [reparabil automat]"
                } else {
                    ""
                }
            );
        }
        md += "\n";
    }
    md + "Verificările sunt automate și euristice; regulile magazinelor se schimbă, deci confirmă cerințele curente în fiecare consolă.\n"
}

/// Prompt pentru o sesiune de reparații cu Claude Code în depozitul aplicației.
pub fn repair_prompt(name: &str, res: &Audit) -> String {
    let items = res
        .findings
        .iter()
        .enumerate()
        .map(|(i, x)| format!("{}. [{}] {}", i + 1, x.sev, x.msg))
        .collect::<Vec<_>>()
        .join("\n");
    let kinds = if res.kind.is_empty() {
        "necunoscut".to_string()
    } else {
        res.kind.join(", ")
    };
    let mut stores: Vec<&str> = vec![];
    for x in &res.findings {
        for s in &x.stores {
            if *s != "*" && !stores.contains(s) {
                stores.push(s);
            }
        }
    }
    let st = if stores.is_empty() {
        "magazinele alese".to_string()
    } else {
        stores.join(", ")
    };
    let items = if items.is_empty() {
        "(nicio problemă automată)".to_string()
    } else {
        items
    };
    format!(
        "Ești în depozitul aplicației „{name}” (tip: {kinds}). Pregătește-o pentru publicare în magazine.\n\nProbleme găsite de auditul automat:\n{items}\n\nSarcini:\n1. Repară fiecare problemă de mai sus în cod, fără să schimbi comportamentul aplicației. Dacă o reparație cere o decizie (licență, politică de confidențialitate, dependențe Google), propune varianta și explică-o.\n2. Rulează build-ul și testele existente; adaugă teste pentru ce repari.\n3. Caută bug-uri, vulnerabilități (injecții, secrete, dependențe vechi), probleme de accesibilitate și de performanță; repară-le pe cele sigure și listează restul.\n4. Verifică cerințele pentru: {st}.\n5. La final scrie .pecete/REPARATII.md cu ce ai schimbat, ce a rămas și ce trebuie făcut manual.\nFolosește Node 24 sau mai nou, licența Apache-2.0 și identitatea git alexio@trom.tf.\n"
    )
}

/// Adaugă doar fișiere lipsă; nu suprascrie niciodată.
pub fn apply_fixes(root: &Path, name: &str, res: &Audit) -> Vec<String> {
    let mut done = vec![];
    let mut seen: Vec<&str> = vec![];
    for x in &res.findings {
        if let Some(id) = x.fix {
            if seen.contains(&id) {
                continue;
            }
            seen.push(id);
            match id {
                "fastlane" => {
                    let base = root.join("fastlane/metadata/android/en-US");
                    let _ = std::fs::create_dir_all(base.join("images"));
                    let readme: Vec<String> = read(&root.join("README.md"), 5000)
                        .lines()
                        .filter(|l| !l.trim().is_empty() && !l.starts_with('#'))
                        .map(String::from)
                        .collect();
                    let clean = |s: &str, extra: &[char]| {
                        s.chars()
                            .filter(|c| !['*', '_', '`'].contains(c) && !extra.contains(c))
                            .collect::<String>()
                    };
                    let short: String = clean(
                        readme.first().map(|s| s.as_str()).unwrap_or(name),
                        &['[', ']'],
                    )
                    .chars()
                    .take(80)
                    .collect();
                    let wr = |f: &str, c: &str| {
                        let p = base.join(f);
                        if !p.exists() {
                            let _ = std::fs::write(p, format!("{c}\n"));
                        }
                    };
                    wr("title.txt", &name.chars().take(30).collect::<String>());
                    wr("short_description.txt", &short);
                    let full = clean(
                        &readme
                            .iter()
                            .take(8)
                            .cloned()
                            .collect::<Vec<_>>()
                            .join("\n\n"),
                        &[],
                    );
                    wr(
                        "full_description.txt",
                        if full.is_empty() { &short } else { &full },
                    );
                    done.push("fastlane/metadata/android/en-US/{title,short_description,full_description}.txt".to_string());
                }
                "privacy" => {
                    let p = root.join("PRIVACY.md");
                    if !p.exists() {
                        let _ = std::fs::write(
                            p,
                            format!(
                                "# Politica de confidențialitate: {name}\n\n> CIORNĂ generată de PECETE. Verifică fiecare afirmație înainte de publicare și șterge acest paragraf. Magazinele cer ca ea să corespundă exact cu comportamentul aplicației.\n\n- Date colectate: **de completat** (de exemplu „niciuna; aplicația rulează local”).\n- Date trimise unor terți: **de completat**.\n- Permisiuni folosite și motivul lor: **de completat**.\n- Ștergerea datelor: **de completat**.\n- Contact: alexio@trom.tf\n\nUltima actualizare: {}\n",
                                iso_day(now_ms())
                            ),
                        );
                        done.push("PRIVACY.md (ciornă, de completat)".into());
                    }
                }
                "webmanifest" => {
                    let p = root.join("manifest.webmanifest");
                    if !p.exists() {
                        let v = json!({"name": name, "short_name": name.chars().take(12).collect::<String>(), "start_url": "./", "display": "standalone", "background_color": "#16253d", "theme_color": "#16253d", "icons": []});
                        let _ = std::fs::write(p, serde_json::to_string_pretty(&v).unwrap() + "\n");
                        done.push("manifest.webmanifest (fără pictograme: adaugă-le)".into());
                    }
                }
                _ => {}
            }
        }
    }
    done
}
