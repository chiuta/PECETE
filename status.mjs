// SPDX-License-Identifier: Apache-2.0
// Citește starea aplicațiilor din magazine. Fără dependențe; același fișier rulează local (verificări publice, fără chei)
// și în workflow-ul `pecete-status` (verificări cu credențiale, citite din secretele GitHub, nu din interfață).
// Stările returnate: live | in_review | rejected | unknown. „unknown" nu schimbă nimic în plan.
import { createSign, createPrivateKey } from 'node:crypto';
import { writeFileSync } from 'node:fs';

const b64u = (b) => Buffer.from(b).toString('base64url');
const jwt = (header, payload, pem, alg) => {
  const data = b64u(JSON.stringify(header)) + '.' + b64u(JSON.stringify(payload));
  const s = createSign(alg === 'ES256' ? 'SHA256' : 'RSA-SHA256').update(data);
  const sig = alg === 'ES256' ? s.sign({ key: createPrivateKey(pem), dsaEncoding: 'ieee-p1363' }) : s.sign(createPrivateKey(pem));
  return data + '.' + b64u(sig);
};
const R = (state, raw, note = '') => ({ state, raw: String(raw ?? ''), note });
const U = (note) => R('unknown', '', note);
const J = async (f, url, opt) => { const r = await f(url, opt); const t = await r.text(); let j = null; try { j = JSON.parse(t); } catch {} return { status: r.status, j, t }; };

/** Corespondența stărilor magazinelor cu cele din PECETE. Valorile necunoscute nu se mapează (rămân „unknown"). */
export const APPLE_STATE = {
  READY_FOR_SALE: 'live', READY_FOR_DISTRIBUTION: 'live', ACCEPTED: 'live', PENDING_APPLE_RELEASE: 'live', PENDING_DEVELOPER_RELEASE: 'live', PREORDER_READY_FOR_SALE: 'live',
  REJECTED: 'rejected', METADATA_REJECTED: 'rejected', INVALID_BINARY: 'rejected',
  WAITING_FOR_REVIEW: 'in_review', IN_REVIEW: 'in_review', READY_FOR_REVIEW: 'in_review', PROCESSING_FOR_APP_STORE: 'in_review', PROCESSING_FOR_DISTRIBUTION: 'in_review', WAITING_FOR_EXPORT_COMPLIANCE: 'in_review',
};
export const MS_STATE = {
  Published: 'live', Release: 'live',
  CertificationFailed: 'rejected', ReleaseFailed: 'rejected', CommitFailed: 'rejected', PublishFailed: 'rejected',
  Certification: 'in_review', PendingCertification: 'in_review', PendingPublication: 'in_review', Publishing: 'in_review', PendingRelease: 'in_review', PendingCommit: 'in_review', CommitStarted: 'in_review',
};

/* ---------- verificări publice (fără credențiale) ---------- */
export const PUBLIC = {
  async appstore(id, f, B) { // id = bundle id
    const { j } = await J(f, `${B.apple || 'https://itunes.apple.com'}/lookup?bundleId=${encodeURIComponent(id)}`);
    return j?.resultCount > 0 ? R('live', j.results[0].version, 'găsit în App Store') : U('nu apare (încă) în App Store');
  },
  async play(id, f, B) { // id = nume pachet
    const r = await f(`${B.play || 'https://play.google.com'}/store/apps/details?id=${encodeURIComponent(id)}&hl=en`, { redirect: 'manual' });
    return r.status === 200 ? R('live', 200, 'pagina din Google Play există') : U(`Google Play răspunde ${r.status}`);
  },
  async fdroid(id, f, B) {
    const { status, j } = await J(f, `${B.fdroid || 'https://f-droid.org'}/api/v1/packages/${encodeURIComponent(id)}`);
    return status === 200 && j?.packageName ? R('live', j.suggestedVersionName || j.suggestedVersionCode, 'în F-Droid') : U('nu este (încă) în F-Droid');
  },
  async izzy(id, f, B) {
    const { status, j } = await J(f, `${B.izzy || 'https://apt.izzysoft.de'}/fdroid/api/v1/packages/${encodeURIComponent(id)}`);
    return status === 200 && j?.packageName ? R('live', j.suggestedVersionName || j.suggestedVersionCode, 'în IzzyOnDroid') : U('nu este (încă) în IzzyOnDroid');
  },
  async snap(id, f, B) { // id = nume snap
    const { status, j } = await J(f, `${B.snap || 'https://api.snapcraft.io'}/v2/snaps/info/${encodeURIComponent(id)}?fields=version`, { headers: { 'Snap-Device-Series': '16' } });
    return status === 200 && j?.snap ? R('live', j['channel-map']?.[0]?.version || '', 'în Snap Store') : U('nu este (încă) în Snap Store');
  },
  async extensions(id, f, B) { // id = slug Firefox Add-ons
    const { status, j } = await J(f, `${B.amo || 'https://addons.mozilla.org'}/api/v5/addons/addon/${encodeURIComponent(id)}/`);
    return status === 200 && j?.slug ? R('live', j.current_version?.version || '', 'în Firefox Add-ons') : U('nu este (încă) în Firefox Add-ons');
  },
  async msstore(id, f, B) { // id = Store ID (ex. 9NBLGGH4R315)
    const r = await f(`${B.msstore || 'https://apps.microsoft.com'}/detail/${encodeURIComponent(id)}`, { redirect: 'manual' });
    return r.status === 200 ? R('live', 200, 'pagina din Microsoft Store există') : U(`Microsoft Store răspunde ${r.status}`);
  },
};

/* ---------- verificări cu credențiale (rulează în workflow; cheile vin din secrete) ---------- */
export const PRIVATE = {
  async appstore(id, f, B, env) { // id = bundle id; env: ASC_KEY_ID, ASC_ISSUER_ID, ASC_KEY (conținut .p8)
    if (!env.ASC_KEY_ID || !env.ASC_ISSUER_ID || !env.ASC_KEY) return U('lipsesc secretele App Store Connect');
    const now = Math.floor(Date.now() / 1000);
    const tok = jwt({ alg: 'ES256', kid: env.ASC_KEY_ID, typ: 'JWT' }, { iss: env.ASC_ISSUER_ID, iat: now, exp: now + 600, aud: 'appstoreconnect-v1' }, env.ASC_KEY, 'ES256');
    const h = { authorization: 'Bearer ' + tok }; const base = B.asc || 'https://api.appstoreconnect.apple.com';
    const a = await J(f, `${base}/v1/apps?filter[bundleId]=${encodeURIComponent(id)}&limit=1`, { headers: h });
    if (a.status !== 200) return U(`App Store Connect: HTTP ${a.status}`);
    const app = a.j?.data?.[0]; if (!app) return U('aplicația nu există în contul App Store Connect');
    const v = await J(f, `${base}/v1/apps/${app.id}/appStoreVersions?limit=5`, { headers: h });
    const cur = v.j?.data?.[0]; if (!cur) return U('nicio versiune trimisă');
    const raw = cur.attributes?.appVersionState || cur.attributes?.appStoreState || '';
    return R(APPLE_STATE[raw] || 'unknown', raw, `versiunea ${cur.attributes?.versionString || '?'}`);
  },
  async play(id, f, B, env) { // id = nume pachet; env: PLAY_SERVICE_ACCOUNT_JSON
    if (!env.PLAY_SERVICE_ACCOUNT_JSON) return U('lipsește secretul contului de serviciu Google Play');
    let sa; try { sa = JSON.parse(env.PLAY_SERVICE_ACCOUNT_JSON); } catch { return U('PLAY_SERVICE_ACCOUNT_JSON nu este JSON valid'); }
    const now = Math.floor(Date.now() / 1000), tokUrl = B.googleToken || 'https://oauth2.googleapis.com/token';
    const as = jwt({ alg: 'RS256', typ: 'JWT' }, { iss: sa.client_email, scope: 'https://www.googleapis.com/auth/androidpublisher', aud: tokUrl, iat: now, exp: now + 3000 }, sa.private_key, 'RS256');
    const t = await J(f, tokUrl, { method: 'POST', headers: { 'content-type': 'application/x-www-form-urlencoded' }, body: `grant_type=${encodeURIComponent('urn:ietf:params:oauth:grant-type:jwt-bearer')}&assertion=${as}` });
    if (!t.j?.access_token) return U('autentificare Google eșuată');
    const h = { authorization: 'Bearer ' + t.j.access_token, 'content-type': 'application/json' }, base = (B.playApi || 'https://androidpublisher.googleapis.com') + '/androidpublisher/v3/applications/' + encodeURIComponent(id);
    const e = await J(f, base + '/edits', { method: 'POST', headers: h, body: '{}' });
    if (!e.j?.id) return U(`Google Play: HTTP ${e.status}`);
    try {
      const tr = await J(f, `${base}/edits/${e.j.id}/tracks/production`, { headers: h });
      const rel = tr.j?.releases || []; if (!rel.length) return U('nicio versiune pe pista de producție');
      const st = rel[0].status; // Play nu expune respingerile: doar starea versiunii
      return R(st === 'completed' ? 'live' : st === 'inProgress' ? 'live' : 'unknown', st, st === 'draft' ? 'ciornă: poate fi în review sau netrimisă; Play nu expune decizia' : 'starea versiunii din pista de producție');
    } finally { await f(`${base}/edits/${e.j.id}`, { method: 'DELETE', headers: h }).catch(() => {}); }
  },
  async msstore(id, f, B, env) { // id = Store ID; env: MS_TENANT_ID, MS_CLIENT_ID, MS_CLIENT_SECRET (API-ul pentru aplicații MSIX/UWP)
    if (!env.MS_TENANT_ID || !env.MS_CLIENT_ID || !env.MS_CLIENT_SECRET) return U('lipsesc secretele Partner Center');
    const t = await J(f, `${B.msLogin || 'https://login.microsoftonline.com'}/${env.MS_TENANT_ID}/oauth2/token`, { method: 'POST', headers: { 'content-type': 'application/x-www-form-urlencoded' }, body: `grant_type=client_credentials&client_id=${encodeURIComponent(env.MS_CLIENT_ID)}&client_secret=${encodeURIComponent(env.MS_CLIENT_SECRET)}&resource=${encodeURIComponent('https://manage.devcenter.microsoft.com')}` });
    if (!t.j?.access_token) return U('autentificare Microsoft eșuată');
    const h = { authorization: 'Bearer ' + t.j.access_token }, base = (B.msApi || 'https://manage.devcenter.microsoft.com') + '/v1.0/my/applications/' + encodeURIComponent(id);
    const app = await J(f, base, { headers: h });
    if (app.status === 409) return U('API-ul nu poate gestiona această aplicație (409): vezi Partner Center');
    const sid = app.j?.pendingApplicationSubmission?.id || app.j?.lastPublishedApplicationSubmission?.id; if (!sid) return U('nicio trimitere găsită');
    const s = await J(f, `${base}/submissions/${sid}/status`, { headers: h }); const raw = s.j?.status || '';
    const pending = !!app.j?.pendingApplicationSubmission?.id;
    return R(MS_STATE[raw] || 'unknown', raw, (pending ? 'trimitere în curs' : 'ultima trimitere publicată') + (s.j?.statusDetails?.errors?.length ? ': ' + s.j.statusDetails.errors.map((x) => x.details).join('; ').slice(0, 200) : ''));
  },
  async huawei(id, f, B, env) { // id = appId; env: HUAWEI_CLIENT_ID, HUAWEI_CLIENT_SECRET. Valorile releaseState nu sunt mapate (neverificate): se afișează brut.
    if (!env.HUAWEI_CLIENT_ID || !env.HUAWEI_CLIENT_SECRET) return U('lipsesc secretele AppGallery Connect');
    const base = B.huawei || 'https://connect-api.cloud.huawei.com';
    const t = await J(f, base + '/api/oauth2/v1/token', { method: 'POST', headers: { 'content-type': 'application/json' }, body: JSON.stringify({ grant_type: 'client_credentials', client_id: env.HUAWEI_CLIENT_ID, client_secret: env.HUAWEI_CLIENT_SECRET }) });
    if (!t.j?.access_token) return U('autentificare Huawei eșuată');
    const r = await J(f, `${base}/api/publish/v2/app-info?appId=${encodeURIComponent(id)}`, { headers: { authorization: 'Bearer ' + t.j.access_token, client_id: env.HUAWEI_CLIENT_ID } });
    const rs = r.j?.appInfo?.releaseState; return rs == null ? U('răspuns Huawei fără releaseState') : R('unknown', rs, `releaseState=${rs} (cod Huawei, neinterpretat: verifică în consolă)`);
  },
};

/** ids: { <store>: "<id>" } ; mode: 'public' | 'private' | 'both'. Returnează { <store>: {state,raw,note,source} }. */
export async function checkAll(ids, { mode = 'public', env = {}, fetchFn = fetch, bases = {} } = {}) {
  const out = {};
  for (const [store, id] of Object.entries(ids || {})) {
    if (!id) continue;
    const tries = [];
    if (mode !== 'private' && PUBLIC[store]) tries.push(['public', PUBLIC[store]]);
    if (mode !== 'public' && PRIVATE[store]) tries.push(['private', PRIVATE[store]]);
    for (const [src, fn] of tries) {
      try { const r = await fn(String(id), fetchFn, bases, env); out[store] = { ...r, source: src }; if (r.state !== 'unknown') break; }
      catch (e) { out[store] = { ...U('eroare: ' + String(e.message || e).slice(0, 120)), source: src }; }
    }
    if (!out[store]) out[store] = { ...U('magazin fără citire automată'), source: 'none' };
  }
  return out;
}

/** Aplică rezultatele într-un plan Rollout: doar înainte (submitted→in_review→live/rejected); nu atinge nimic marcat manual ca rezolvat. */
export function applyToRollout(RO, repo, results, now = Date.now()) {
  const changed = [];
  for (const [store, r] of Object.entries(results)) {
    const it = Object.values(RO.s.items).find((i) => i.repo.toLowerCase() === repo.toLowerCase() && i.store === store);
    if (!it || !['submitted', 'in_review'].includes(it.status)) continue;
    if (r.state === 'unknown' || r.state === it.status) continue;
    if (r.state === 'in_review' && it.status === 'in_review') continue;
    RO.record(it.repo, store, r.state, `citit automat (${r.source}): ${r.raw || r.note}`.slice(0, 200)); changed.push({ store, to: r.state });
  }
  return changed;
}

// Rulare ca script în workflow: node .pecete/status.mjs  (IDS_JSON și secretele vin din mediu) -> status.json
if (process.argv[1] && process.argv[1].endsWith('status.mjs') && process.env.PECETE_STATUS_RUN) {
  const ids = JSON.parse(process.env.IDS_JSON || '{}');
  checkAll(ids, { mode: 'both', env: process.env }).then((o) => { writeFileSync('status.json', JSON.stringify(o, null, 1)); console.log(JSON.stringify(o, null, 1)); });
}
