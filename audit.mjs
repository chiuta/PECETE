// SPDX-License-Identifier: Apache-2.0
// PECETE audit: verifică o aplicație înainte de publicare și poate adăuga fișiere lipsă (doar adiții sigure).
import { readdirSync, readFileSync, statSync, existsSync, writeFileSync, mkdirSync } from 'node:fs';
import { join, relative, extname, basename } from 'node:path';

const SKIP = new Set(['.git', 'node_modules', 'target', 'build', 'dist', '.gradle', '.idea', 'Pods', 'vendor']);
const TEXT = new Set(['.html', '.htm', '.js', '.mjs', '.ts', '.json', '.toml', '.gradle', '.kts', '.xml', '.kt', '.java', '.rs', '.md', '.yml', '.yaml', '.plist', '.swift', '.css', '.txt', '.cfg', '.properties']);

function walk(dir, out = [], depth = 0) {
  if (depth > 8 || out.length > 4000) return out;
  let ents; try { ents = readdirSync(dir, { withFileTypes: true }); } catch { return out; }
  for (const e of ents) {
    if (SKIP.has(e.name)) continue;
    const p = join(dir, e.name);
    if (e.isSymbolicLink()) continue; // nu urmăm legături simbolice: pot arăta în afara depozitului
    if (e.isDirectory()) walk(p, out, depth + 1); else out.push(p);
  }
  return out;
}
const read = (p, max = 400000) => { try { const s = statSync(p); if (s.size > max) return readFileSync(p, 'utf8').slice(0, max); return readFileSync(p, 'utf8'); } catch { return ''; } };

export function detect(files, root) {
  const rel = files.map((f) => relative(root, f));
  const has = (re) => rel.some((r) => re.test(r));
  return {
    rust: has(/(^|\/)Cargo\.toml$/),
    android: has(/(^|\/)(build\.gradle(\.kts)?|AndroidManifest\.xml)$/),
    ios: has(/\.(xcodeproj|xcworkspace)\//) || has(/Info\.plist$/),
    extension: rel.some((r) => /(^|\/)manifest\.json$/.test(r) && /"manifest_version"/.test(read(join(root, r), 20000))),
    html: has(/\.html?$/) && !has(/(^|\/)Cargo\.toml$/),
    node: has(/(^|\/)package\.json$/),
  };
}

const SECRET_RES = [
  [/-----BEGIN (RSA |EC |OPENSSH |PGP )?PRIVATE KEY-----/, 'cheie privată'],
  [/\bAKIA[0-9A-Z]{16}\b/, 'cheie AWS'],
  [/\bgh[pousr]_[A-Za-z0-9]{30,}\b/, 'token GitHub'],
  [/\bAIza[0-9A-Za-z_\-]{35}\b/, 'cheie API Google'],
  [/\bxox[baprs]-[A-Za-z0-9-]{10,}\b/, 'token Slack'],
];
const TRACKERS = /(google-analytics\.com|googletagmanager\.com|connect\.facebook\.net|hotjar\.com|segment\.com\/analytics|mixpanel\.com|sentry\.io|doubleclick\.net|crashlytics)/i;
const SDK_TRACKERS = /com\.google\.firebase[.:](firebase-)?analytics|firebase-analytics|crashlytics|play-services-ads|com\.facebook\.android|sentry-android|io\.sentry:|appsflyer|amplitude/i;

/** returnează [{id, sev: 'blocant'|'avertisment'|'sugestie', stores:[...], msg, fix?}] */
export function audit(root) {
  const files = walk(root);
  const rel = (f) => relative(root, f);
  const kind = detect(files, root);
  const F = [];
  const add = (id, sev, stores, msg, fix) => F.push({ id, sev, stores, msg, ...(fix ? { fix } : {}) });
  const names = files.map(rel);
  const anyName = (re) => names.some((n) => re.test(n));
  const text = new Map();
  let budget = 24e6; // plafon total de citire: un depozit ostil nu poate umple memoria
  for (const f of files) if (budget > 0 && (TEXT.has(extname(f).toLowerCase()) || basename(f).startsWith('.'))) { const t = read(f); budget -= t.length; text.set(rel(f), t); }
  for (const n of names) if (/(^|\/)(\.env(\..+)?|id_(rsa|dsa|ecdsa|ed25519)|.+\.(pem|key|p12|pfx|jks|keystore|ppk|kdbx))$/i.test(n) && !/\.(pub|example|sample)$/i.test(n)) add('fisier-secret:' + n, 'blocant', ['*'], `Fișier care arată a cheie sau secret în depozit: ${n}. Scoate-l din depozit și din istoric, apoi rotește cheia.`);

  // ---------- generale ----------
  if (!anyName(/^(LICENSE|LICENCE|COPYING)(\.\w+)?$/i)) add('licenta', 'blocant', ['fdroid', 'flathub', 'izzy', 'snap', 'winget'], 'Lipsește fișierul LICENSE. F-Droid, Flathub și IzzyOnDroid cer o licență liberă explicită; winget și Snap o cer în metadate.');
  if (!anyName(/^README(\.\w+)?$/i)) add('readme', 'avertisment', ['*'], 'Lipsește README. Magazinele și utilizatorii au nevoie de o descriere a aplicației.');
  if (!anyName(/(^|\/)(PRIVACY|privacy)(-policy)?\.(md|html|txt)$/) && !anyName(/privacy/i)) add('confidentialitate', 'blocant', ['play', 'appstore', 'msstore', 'galaxy', 'huawei', 'chrome', 'edge', 'firefox'], 'Nu există o politică de confidențialitate. Google Play, App Store, Microsoft Store, Samsung, Huawei și magazinele de extensii cer un URL public.', 'privacy');
  for (const [p, t] of text) {
    if (/CIORNĂ generată de PECETE/.test(t) && /PRIVACY/i.test(p)) add('privacy-ciorna', 'blocant', ['play', 'appstore', 'msstore', 'galaxy', 'huawei', 'chrome', 'edge', 'firefox'], 'PRIVACY.md este încă ciorna generată de PECETE. Completează-o cu datele reale și șterge nota de ciornă.');
    for (const [re, what] of SECRET_RES) if (re.test(t)) { add('secret:' + p, 'blocant', ['*'], `Posibil secret în cod (${what}) în ${p}. Rotește-l și scoate-l din istoric înainte de publicare.`); break; }
  }
  if (!anyName(/^\.gitignore$/)) add('gitignore', 'sugestie', ['*'], 'Lipsește .gitignore.');

  // ---------- Android ----------
  if (kind.android) {
    const gradle = [...text].filter(([p]) => /\.gradle(\.kts)?$/.test(p)).map(([, t]) => t).join('\n');
    const manifests = [...text].filter(([p]) => /AndroidManifest\.xml$/.test(p)).map(([, t]) => t).join('\n');
    if (/com\.google\.firebase|com\.google\.android\.gms|play-services|com\.google\.android\.play|crashlytics/i.test(gradle)) add('gms', 'blocant', ['fdroid', 'izzy', 'huawei'], 'Dependențe Google (Firebase, Play Services) găsite. F-Droid le respinge; Huawei nu are Google Mobile Services, iar aplicația cere adaptare la HMS.');
    const tsdk = /targetSdk(?:Version)?\s*[=(]?\s*(\d+)/.exec(gradle);
    if (!tsdk) add('targetsdk', 'avertisment', ['play'], 'Nu am găsit targetSdk în fișierele Gradle. Google Play cere un nivel API țintă recent; verifică cerința actuală în Play Console.');
    else if (+tsdk[1] < 35) add('targetsdk-vechi', 'blocant', ['play'], `targetSdk este ${tsdk[1]}. Google Play cere un nivel țintă recent; urcă-l la cel cerut în prezent (verifică în Play Console) și testează.`);
    if (!/versionCode/.test(gradle)) add('versioncode', 'avertisment', ['play', 'fdroid', 'galaxy', 'huawei'], 'Nu am găsit versionCode. Magazinele resping un versionCode neschimbat; F-Droid îl citește pentru actualizări.');
    if (!anyName(/(^|\/)fastlane\/metadata\/android\/[^/]+\/(title|short_description|full_description)\.txt$/)) add('fastlane', 'avertisment', ['fdroid', 'izzy', 'play', 'galaxy'], 'Lipsesc metadatele fastlane (titlu, descriere scurtă și lungă). F-Droid le citește din depozit.', 'fastlane');
    if (!anyName(/fastlane\/metadata\/android\/[^/]+\/images\/icon\.png$/)) add('icoana', 'avertisment', ['fdroid', 'play'], 'Lipsește pictograma în fastlane/metadata/android/*/images/icon.png.');
    if (!/android:allowBackup/.test(manifests) && manifests) add('allowbackup', 'sugestie', ['play'], 'AndroidManifest nu setează explicit android:allowBackup; decide dacă datele aplicației pot fi salvate în cloud.');
    if (/usesCleartextTraffic\s*=\s*"true"/.test(manifests)) add('cleartext', 'avertisment', ['play'], 'usesCleartextTraffic="true": trafic HTTP necriptat permis. Folosește HTTPS.');
    if (/REQUEST_INSTALL_PACKAGES|MANAGE_EXTERNAL_STORAGE|QUERY_ALL_PACKAGES|READ_SMS|READ_CALL_LOG/.test(manifests)) add('permisiuni-sensibile', 'avertisment', ['play'], 'Permisiuni sensibile în manifest (de exemplu MANAGE_EXTERNAL_STORAGE, QUERY_ALL_PACKAGES, SMS). Google Play cere un formular de justificare și le respinge adesea.');
    if (/android:debuggable\s*=\s*"true"/.test(manifests)) add('debuggable', 'blocant', ['*'], 'android:debuggable="true" în manifest.');
  }

  // ---------- Rust ----------
  if (kind.rust) {
    const cargo = text.get('Cargo.toml') || [...text].find(([p]) => /(^|\/)Cargo\.toml$/.test(p))?.[1] || '';
    for (const k of ['description', 'license', 'repository', 'version']) if (!new RegExp('^\\s*' + k + '\\s*=', 'm').test(cargo)) add('cargo-' + k, 'avertisment', ['winget', 'snap', 'flathub'], `Cargo.toml nu are „${k}”; pachetele pentru winget, Snap și Flathub îl folosesc.`);
    if (!anyName(/(^|\/)Cargo\.lock$/)) add('cargo-lock', 'avertisment', ['flathub', 'fdroid'], 'Cargo.lock nu e în depozit; construcțiile reproductibile (Flathub, distribuții) îl cer pentru aplicații.');
    if (!anyName(/(^|\/)(icon|logo)[^/]*\.(png|svg|ico)$/i)) add('icoana-desktop', 'avertisment', ['msstore', 'flathub', 'snap', 'winget'], 'Nu am găsit o pictogramă (icon.png/svg/ico) pentru pachetele desktop.');
    if (!anyName(/\.(desktop|metainfo\.xml|appdata\.xml)$/)) add('metainfo', 'sugestie', ['flathub', 'snap'], 'Lipsește fișierul .desktop sau metainfo.xml, cerut de Flathub și util pentru Snap.');
    if (/\bunsafe\s*\{/.test([...text].filter(([p]) => p.endsWith('.rs')).map(([, t]) => t).join('\n'))) add('unsafe', 'sugestie', ['*'], 'Cod `unsafe` în sursă: documentează și limitează blocurile.');
  }

  // ---------- HTML ----------
  if (kind.html) {
    const htmls = [...text].filter(([p]) => /\.html?$/.test(p));
    const main = htmls.find(([p]) => /(^|\/)index\.html$/.test(p)) || htmls[0];
    if (main) {
      const t = main[1];
      if (!/<meta[^>]{1,400}name=["']viewport["']/i.test(t)) add('viewport', 'avertisment', ['pwabuilder', 'msstore', 'play'], `${main[0]} nu are meta viewport; aplicația nu va arăta bine pe telefon.`);
      if (!/<html[^>]{1,400}lang=/i.test(t)) add('lang', 'sugestie', ['*'], `${main[0]} nu declară limba în <html lang>.`);
      if (!/<title>[^<]+<\/title>/i.test(t)) add('title', 'avertisment', ['*'], `${main[0]} nu are <title>.`);
      const ext = [...t.matchAll(/<(?:script|link|img)[^>]{1,400}(?:src|href)=["'](https?:)?\/\/(?!localhost)([^"']+)["']/gi)].map((m) => m[2].split('/')[0]);
      const extU = [...new Set(ext)].slice(0, 8);
      if (extU.length) add('resurse-externe', 'avertisment', ['*'], `Resurse încărcate de pe servere externe (${extU.join(', ')}). Aplicațiile „single-file, offline” nu ar trebui să depindă de rețea; încorporează-le.`);
      if (TRACKERS.test(t)) add('tracker', 'blocant', ['fdroid', 'izzy', 'play', 'appstore'], 'Cod de urmărire găsit (analytics/telemetrie). Declară-l în politica de confidențialitate sau scoate-l; F-Droid îl respinge.');
    }
    if (!anyName(/(^|\/)(manifest\.webmanifest|manifest\.json)$/)) add('webmanifest', 'avertisment', ['pwabuilder', 'msstore', 'play'], 'Lipsește manifestul web. PWABuilder cere un manifest valid și un URL public HTTPS.', 'webmanifest');
    if (!anyName(/(^|\/)(sw|service-worker)\.js$/)) add('service-worker', 'sugestie', ['pwabuilder'], 'Nu există service worker; aplicația nu funcționează offline ca PWA.');
  }

  // ---------- Extensii ----------
  if (kind.extension) {
    const mp = names.find((n) => /(^|\/)manifest\.json$/.test(n) && /"manifest_version"/.test(text.get(n) || ''));
    let m = {}; try { m = JSON.parse(text.get(mp) || '{}'); } catch { add('manifest-invalid', 'blocant', ['chrome', 'firefox', 'edge'], `${mp} nu este JSON valid.`); }
    if (m.manifest_version && m.manifest_version < 3) add('mv3', 'blocant', ['chrome', 'edge'], 'manifest_version este 2; Chrome și Edge cer Manifest V3.');
    for (const k of ['name', 'version', 'description']) if (!m[k]) add('ext-' + k, 'blocant', ['chrome', 'firefox', 'edge'], `manifest.json nu are „${k}”.`);
    if (!m.icons || !m.icons['128']) add('ext-icoane', 'avertisment', ['chrome', 'firefox', 'edge'], 'manifest.json nu are pictograma de 128 px.');
    const perms = [...(m.permissions || []), ...(m.host_permissions || [])];
    if (perms.some((p) => /<all_urls>|\*:\/\/\*\/\*/.test(p))) add('ext-permisiuni', 'avertisment', ['chrome', 'firefox', 'edge'], 'Permisiuni foarte largi (<all_urls>). Magazinele cer justificare și prelungesc revizuirea; restrânge dacă se poate.');
    if (!m.browser_specific_settings?.gecko?.id) add('gecko-id', 'avertisment', ['firefox'], 'Lipsește browser_specific_settings.gecko.id, cerut de Firefox Add-ons pentru actualizări.');
    const js = [...text].filter(([p]) => /\.(js|mjs|html)$/.test(p)).map(([, t]) => t).join('\n');
    if (/\beval\s*\(|new Function\s*\(/.test(js)) add('ext-eval', 'blocant', ['chrome', 'firefox', 'edge'], 'eval() sau new Function() în cod; magazinele resping codul executat dinamic.');
    if (/<script[^>]{1,400}src=["']https?:\/\//i.test(js)) add('ext-cod-remote', 'blocant', ['chrome', 'firefox', 'edge'], 'Script încărcat de la un server extern; Manifest V3 interzice codul găzduit de la distanță.');
  }

  // ---------- iOS ----------
  if (kind.ios) {
    if (!anyName(/PrivacyInfo\.xcprivacy$/)) add('privacy-manifest', 'blocant', ['appstore'], 'Lipsește PrivacyInfo.xcprivacy; App Store cere un manifest de confidențialitate.');
    if (!anyName(/\.(xcassets)\//)) add('ios-icoane', 'avertisment', ['appstore'], 'Nu am găsit un catalog de active (xcassets) cu pictograma aplicației.');
  }

  // ---------- Node ----------
  if (kind.node && !kind.extension) {
    let pj = {}; try { pj = JSON.parse(text.get('package.json') || '{}'); } catch {}
    for (const k of ['name', 'version', 'license', 'description']) if (pj.name !== undefined && !pj[k]) add('npm-' + k, 'avertisment', ['snap', 'winget'], `package.json nu are „${k}”.`);
    if (!anyName(/(^|\/)(package-lock\.json|pnpm-lock\.yaml|yarn\.lock)$/)) add('lockfile', 'avertisment', ['*'], 'Nu există fișier lock; construcțiile nu sunt reproductibile.');
    if (pj.engines?.node && !/24|25|26|>=\s*2[4-9]/.test(pj.engines.node)) add('node-vechi', 'sugestie', ['*'], `engines.node = ${pj.engines.node}; proiectele tale folosesc Node 24 sau mai nou.`);
  }

  // ---------- CI și semnare ----------
  if (!anyName(/^\.github\/workflows\/.+\.ya?ml$/)) add('ci', 'sugestie', ['*'], 'Nu există workflow-uri GitHub Actions. PECETE le adaugă la pasul 3.');
  if (!anyName(/^\.github\/workflows\/pecete-sign\.ya?ml$/)) add('pecete-sign', 'sugestie', ['*'], 'Semnarea PECETE nu e instalată în acest depozit.');
  // fapte folosite la kiturile de trimitere (declarații de confidențialitate, „Data safety")
  const mf = [...text].filter(([p]) => /AndroidManifest\.xml$/.test(p)).map(([, t]) => t).join('\n');
  const web = [...text].filter(([p]) => /\.(html?|js|mjs)$/.test(p)).map(([, t]) => t).join('\n').slice(0, 3e6);
  const readmeKey = [...text.keys()].find((k) => /(^|\/)README(\.\w+)?$/i.test(k));
  const facts = {
    permissions: [...mf.matchAll(/uses-permission[^>]{0,200}android:name="([^"]{1,120})"/g)].map((m) => m[1].replace('android.permission.', '')).slice(0, 40),
    externalHosts: [...new Set([...web.matchAll(/https?:\/\/([a-z0-9.-]{3,60})/gi)].map((m) => m[1].toLowerCase()))].filter((h) => !/^(localhost|127\.|www\.w3\.org|schema\.org)/.test(h)).slice(0, 30),
    trackers: TRACKERS.test(web) || SDK_TRACKERS.test(mf + [...text].filter(([p]) => /\.gradle|\.toml$|pubspec/.test(p)).map(([, t]) => t).join('\n')),
    network: /android\.permission\.INTERNET/.test(mf) || /\b(retrofit2?|okhttp3?|volley|ktor)\b|package:dio\//i.test([...text].filter(([p]) => /\.gradle|\.toml$|pubspec|\.(kt|java|dart)$/.test(p)).map(([, t]) => t).join('\n')) || /\bfetch\s*\(|XMLHttpRequest|WebSocket|HttpURLConnection|OkHttp|reqwest|URLSession/.test(web + [...text].filter(([p]) => /\.(kt|java|rs|swift)$/.test(p)).map(([, t]) => t).join('').slice(0, 2e6)),
    readme: readmeKey ? text.get(readmeKey).slice(0, 20000) : '',
  };
  return { kind: Object.keys(kind).filter((k) => kind[k]), findings: F, files: files.length, facts };
}

const SEV = { blocant: 0, avertisment: 1, sugestie: 2 };
export function report(name, res) {
  const f = [...res.findings].sort((a, b) => SEV[a.sev] - SEV[b.sev]);
  const c = (s) => f.filter((x) => x.sev === s).length;
  let md = `# Audit PECETE: ${name}\n\nTip detectat: ${res.kind.join(', ') || 'necunoscut'} · ${res.files} fișiere verificate\n\n`;
  md += `Blocante: ${c('blocant')} · Avertismente: ${c('avertisment')} · Sugestii: ${c('sugestie')}\n\n`;
  if (!f.length) return md + 'Nicio problemă găsită de verificările automate. Asta nu înlocuiește o revizuire a codului.\n';
  for (const sev of ['blocant', 'avertisment', 'sugestie']) {
    const g = f.filter((x) => x.sev === sev); if (!g.length) continue;
    md += `## ${{ blocant: 'Blocante', avertisment: 'Avertismente', sugestie: 'Sugestii' }[sev]}\n\n`;
    for (const x of g) md += `- ${x.msg} (magazine: ${x.stores.join(', ')})${x.fix ? ' [reparabil automat]' : ''}\n`;
    md += '\n';
  }
  md += 'Verificările sunt automate și euristice; regulile magazinelor se schimbă, deci confirmă cerințele curente în fiecare consolă.\n';
  return md;
}

/** prompt pentru o sesiune de reparații cu Claude Code în depozitul aplicației */
export function repairPrompt(name, res) {
  const items = res.findings.filter((x) => !x.fix || true).map((x, i) => `${i + 1}. [${x.sev}] ${x.msg}`).join('\n');
  return `Ești în depozitul aplicației „${name}” (tip: ${res.kind.join(', ') || 'necunoscut'}). Pregătește-o pentru publicare în magazine.\n\nProbleme găsite de auditul automat:\n${items || '(nicio problemă automată)'}\n\nSarcini:\n1. Repară fiecare problemă de mai sus în cod, fără să schimbi comportamentul aplicației. Dacă o reparație cere o decizie (licență, politică de confidențialitate, dependențe Google), propune varianta și explică-o.\n2. Rulează build-ul și testele existente; adaugă teste pentru ce repari.\n3. Caută bug-uri, vulnerabilități (injecții, secrete, dependențe vechi), probleme de accesibilitate și de performanță; repară-le pe cele sigure și listează restul.\n4. Verifică cerințele pentru: ${[...new Set(res.findings.flatMap((x) => x.stores))].filter((s) => s !== '*').join(', ') || 'magazinele alese'}.\n5. La final scrie .pecete/REPARATII.md cu ce ai schimbat, ce a rămas și ce trebuie făcut manual.\nFolosește Node 24 sau mai nou, licența Apache-2.0 și identitatea git alexio@trom.tf.\n`;
}

const FIXES = {
  fastlane(root, name) {
    const base = join(root, 'fastlane/metadata/android/en-US');
    mkdirSync(join(base, 'images'), { recursive: true });
    const readme = read(join(root, 'README.md'), 5000).split('\n').filter((l) => l.trim() && !l.startsWith('#'));
    const short = (readme[0] || `${name}`).replace(/[*_`\[\]]/g, '').slice(0, 80);
    const wr = (f, c) => { const p = join(base, f); if (!existsSync(p)) { writeFileSync(p, c + '\n'); return true; } return false; };
    wr('title.txt', name.slice(0, 30)); wr('short_description.txt', short);
    wr('full_description.txt', readme.slice(0, 8).join('\n\n').replace(/[*_`]/g, '') || short);
    return ['fastlane/metadata/android/en-US/{title,short_description,full_description}.txt'];
  },
  privacy(root, name) {
    const p = join(root, 'PRIVACY.md');
    if (existsSync(p)) return [];
    writeFileSync(p, `# Politica de confidențialitate: ${name}\n\n> CIORNĂ generată de PECETE. Verifică fiecare afirmație înainte de publicare și șterge acest paragraf. Magazinele cer ca ea să corespundă exact cu comportamentul aplicației.\n\n- Date colectate: **de completat** (de exemplu „niciuna; aplicația rulează local”).\n- Date trimise unor terți: **de completat**.\n- Permisiuni folosite și motivul lor: **de completat**.\n- Ștergerea datelor: **de completat**.\n- Contact: alexio@trom.tf\n\nUltima actualizare: ${new Date().toISOString().slice(0, 10)}\n`);
    return ['PRIVACY.md (ciornă, de completat)'];
  },
  webmanifest(root, name) {
    const p = join(root, 'manifest.webmanifest');
    if (existsSync(p)) return [];
    writeFileSync(p, JSON.stringify({ name, short_name: name.slice(0, 12), start_url: './', display: 'standalone', background_color: '#16253d', theme_color: '#16253d', icons: [] }, null, 2) + '\n');
    return ['manifest.webmanifest (fără pictograme: adaugă-le)'];
  },
};
export function applyFixes(root, name, res) {
  const done = [];
  for (const id of new Set(res.findings.map((f) => f.fix).filter(Boolean))) done.push(...FIXES[id](root, name));
  return done;
}
