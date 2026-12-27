// SPDX-License-Identifier: Apache-2.0
// Server local pentru interfața PECETE. Ascultă doar pe 127.0.0.1, cere un jeton per sesiune
// și folosește GitHub CLI (`gh`) deja autentificat: nicio parolă și niciun token nu trec prin interfață.
import { createServer } from 'node:http';
import { spawn } from 'node:child_process';
import { randomBytes, timingSafeEqual, createHash, generateKeyPairSync, createPublicKey, createPrivateKey } from 'node:crypto';
import { readFileSync, writeFileSync, mkdirSync, existsSync, chmodSync } from 'node:fs';
import { homedir } from 'node:os';
import { join, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';
import { seal, unseal } from '../seal.mjs';
import { secure } from '../secure.mjs';
import { Registry, keyIdOfPub } from '../keys.mjs';

// Acces din telefon sau tabletă prin GitHub Codespaces: adresa redirecționată a portului (privat, cu autentificare GitHub) e singura gazdă în plus acceptată.
// Cheia de lansare și cookie-ul de sesiune rămân obligatorii. Apare doar când rulezi în Codespaces (variabilele sunt setate de GitHub).
const esc2 = (x) => x.replace(/[.*+?^${}()|[\]\\]/g, '\\$&');
const FWD_HOST_RE = (/^[a-z0-9-]+$/i.test(process.env.CODESPACE_NAME || '') && /^[a-z0-9.-]+$/i.test(process.env.GITHUB_CODESPACES_PORT_FORWARDING_DOMAIN || ''))
  ? new RegExp(`^${esc2(process.env.CODESPACE_NAME)}-\\d+\\.${esc2(process.env.GITHUB_CODESPACES_PORT_FORWARDING_DOMAIN)}$`, 'i') : null;
import { pinWorkflow, DEPENDABOT } from '../pins.mjs';
import { Journal, notify } from '../journal.mjs';
import { handleExtras } from './extras.mjs';
import { handleExtras2 } from './extras2.mjs';
import { handleExtras3 } from './extras3.mjs';
import { runHealth } from '../health.mjs';

const here = dirname(fileURLToPath(import.meta.url));
const HOME = process.env.PECETE_HOME || join(homedir(), '.pecete');
const WORKFLOW_PATH = '.github/workflows/pecete-sign.yml';
const GIT_NAME = process.env.PECETE_GIT_NAME || 'Alexio';
const GIT_EMAIL = process.env.PECETE_GIT_EMAIL || 'alexio@trom.tf';
const TOKEN = randomBytes(24).toString('hex');
const LAUNCH = randomBytes(16).toString('hex');   // cheie de lansare, valabilă o singură dată
const SESSION = randomBytes(24).toString('hex');  // cookie de sesiune (HttpOnly, SameSite=Strict)
let launchUsed = false;
const safeEq = (a, b) => { const x = Buffer.from(String(a ?? '')), y = Buffer.from(String(b)); return x.length === y.length && timingSafeEqual(x, y); };
const cookieOk = (req) => safeEq(/(?:^|;\s*)pecete=([0-9a-f]+)/.exec(req.headers.cookie || '')?.[1], SESSION);
const REPO_RE = /^[A-Za-z0-9][A-Za-z0-9._-]{0,99}\/[A-Za-z0-9._-]{1,100}$/;
const badRepo = (r) => typeof r !== 'string' || !REPO_RE.test(r) || r.includes('..');
function checkBody(o, depth = 0) { // respinge nume de depozit ostile oriunde apar în cerere
  if (!o || typeof o !== 'object' || depth > 6) return;
  for (const [k, v] of Object.entries(o)) {
    if (k === 'repo' && badRepo(v)) throw Object.assign(new Error('Nume de depozit invalid'), { code: 'BAD' });
    if (k === 'repos' && Array.isArray(v)) for (const x of v) { if (badRepo(typeof x === 'string' ? x : x?.repo)) throw Object.assign(new Error('Nume de depozit invalid'), { code: 'BAD' }); }
    if (v && typeof v === 'object') checkBody(v, depth + 1);
  }
}
let vaultFails = 0, vaultLockUntil = 0;

const keyPath = () => join(HOME, 'pecete.key');
const pubPath = () => join(HOME, 'pecete.pub');
const androidMeta = () => join(HOME, 'android.json');
const jksPath = () => join(HOME, 'android-release.jks');

function run(cmd, args, { input, timeout = 60000 } = {}) {
  return new Promise((resolve) => {
    let out = '', err = '';
    let p;
    try { p = spawn(cmd, args, { stdio: ['pipe', 'pipe', 'pipe'] }); }
    catch (e) { return resolve({ code: 127, out: '', err: String(e) }); }
    const t = setTimeout(() => p.kill(), timeout);
    p.stdout.on('data', (d) => (out += d));
    p.stderr.on('data', (d) => (err += d));
    p.on('error', (e) => { clearTimeout(t); resolve({ code: 127, out, err: String(e.message || e) }); });
    p.on('close', (code) => { clearTimeout(t); resolve({ code, out: out.trim(), err: err.trim() }); });
    p.stdin.on('error', () => {});
    p.stdin.end(input ?? '');
  });
}
const sleep = (ms) => new Promise((r) => setTimeout(r, ms));
const RATE = /rate limit|secondary rate|abuse detection|HTTP 429|retry-after|try again later/i;
/** gh cu reîncercări: la limită de cereri așteaptă (2×, 4×, 8× pauza de bază) în loc să eșueze imediat. */
async function gh(args, o) {
  const base = +process.env.PECETE_BACKOFF_MS || 15000;
  for (let i = 0; ; i++) {
    const r = await run('gh', args, o);
    if (r.code !== 0 && i < 3 && RATE.test(r.err + ' ' + r.out)) { await sleep(base * 2 ** i); continue; }
    return r;
  }
}

async function ghJson(args) {
  const r = await gh(args);
  if (r.code !== 0) return { error: r.err || r.out || 'gh a eșuat' };
  try { return { data: JSON.parse(r.out) }; } catch { return { error: 'răspuns gh invalid' }; }
}

const keyId = (pem) => {
  const pub = createPublicKey(createPrivateKey(pem));
  return createHash('sha256').update(pub.export({ type: 'spki', format: 'der' })).digest('hex').slice(0, 16);
};

const encKey = () => keyPath() + '.enc', encAndroid = () => androidMeta() + '.enc';
export const MEM = { pem: null, android: null, timer: null };
function lockKeys() { MEM.pem = null; MEM.android = null; if (MEM.timer) clearTimeout(MEM.timer); MEM.timer = null; }
function armLock() { if (MEM.timer) clearTimeout(MEM.timer); MEM.timer = setTimeout(lockKeys, 10 * 60 * 1000); MEM.timer.unref?.(); }
/** Cheia principală: din memorie (deblocată), din fișier (nesecurizat) sau eroare clară dacă e protejată. */
function masterPem() {
  if (MEM.pem) { armLock(); return MEM.pem; }
  if (existsSync(keyPath())) return readFileSync(keyPath(), 'utf8');
  if (existsSync(encKey())) throw new Error('Cheia este protejată cu parolă. Deblochează-o la pasul 10 (Siguranță).');
  throw new Error('Generează mai întâi cheia.');
}
function androidMetaObj() {
  if (MEM.android) { armLock(); return MEM.android; }
  if (existsSync(androidMeta())) return JSON.parse(readFileSync(androidMeta(), 'utf8'));
  if (existsSync(encAndroid())) throw new Error('Cheia Android este protejată cu parolă. Deblochează-o la pasul 10 (Siguranță).');
  throw new Error('Nu există cheie Android.');
}
function keyState() {
  if (!existsSync(pubPath())) return { exists: false, home: HOME };
  const pub = readFileSync(pubPath(), 'utf8');
  const prot = existsSync(encKey());
  return { exists: true, id: keyIdOfPub(pub), pub, home: HOME, protected: prot, unlocked: !prot || !!MEM.pem };
}
function androidState() {
  return { exists: existsSync(jksPath()) && (existsSync(androidMeta()) || existsSync(encAndroid())) };
}

async function state() {
  const v = await gh(['--version']);
  if (v.code === 127) return { gh: { installed: false }, key: keyState(), android: androidState() };
  const u = await gh(['api', 'user', '-q', '.login']);
  return {
    gh: { installed: true, authed: u.code === 0 && !!u.out, user: u.code === 0 ? u.out : null, detail: u.code === 0 ? '' : u.err },
    key: keyState(),
    android: androidState(),
    git: { name: GIT_NAME, email: GIT_EMAIL },
  };
}

function detectKind(names) {
  const has = (n) => names.includes(n);
  if (has('Cargo.toml')) return 'rust';
  if (names.some((n) => /\.(xcodeproj|xcworkspace)$/.test(n))) return 'ios';
  if (has('manifest.json')) return 'extension';
  if (names.some((n) => /^(build|settings)\.gradle(\.kts)?$/.test(n))) return 'android';
  if (has('package.json')) return 'node';
  if (names.some((n) => n.toLowerCase().endsWith('.html'))) return 'html';
  return 'other';
}

async function inspect(repo) {
  const out = { repo, kind: 'other', workflow: false, secrets: [], release: null };
  const root = await ghJson(['api', `repos/${repo}/contents`]);
  if (root.data && Array.isArray(root.data)) out.kind = detectKind(root.data.map((x) => x.name));
  else if (root.error) out.error = root.error.split('\n')[0];
  const wf = await ghJson(['api', `repos/${repo}/contents/.github/workflows`]);
  if (wf.data && Array.isArray(wf.data)) out.workflow = wf.data.some((x) => x.name === 'pecete-sign.yml');
  const sec = await ghJson(['secret', 'list', '-R', repo, '--json', 'name']);
  if (sec.data) out.secrets = sec.data.map((s) => s.name);
  const rel = await ghJson(['release', 'view', '-R', repo, '--json', 'tagName']);
  if (rel.data) out.release = rel.data.tagName;
  return out;
}

function generateKey() {
  mkdirSync(HOME, { recursive: true });
  if (existsSync(pubPath())) return keyState();
  if (existsSync(keyPath())) {
    // cheia privată există: refacem doar partea publică, nu o suprascriem
    writeFileSync(pubPath(), createPublicKey(readFileSync(keyPath(), 'utf8')).export({ type: 'spki', format: 'pem' }));
    return { ...keyState(), recovered: true };
  }
  if (existsSync(keyPath() + '.enc')) throw new Error('Există deja o cheie protejată cu parolă (pecete.key.enc), dar lipsește pecete.pub. Restaurează pecete.pub din copie; nu generez alta peste ea.');
  const { publicKey, privateKey } = generateKeyPairSync('ed25519');
  writeFileSync(keyPath(), privateKey.export({ type: 'pkcs8', format: 'pem' }), { mode: 0o600, flag: 'wx' });
  writeFileSync(pubPath(), publicKey.export({ type: 'spki', format: 'pem' }));
  secure(keyPath());
  return keyState();
}

async function generateAndroid() {
  if (androidState().exists) return androidState();
  mkdirSync(HOME, { recursive: true });
  const password = randomBytes(18).toString('base64url');
  const alias = 'pecete';
  const r = await run('keytool', ['-genkeypair', '-keystore', jksPath(), '-alias', alias, '-keyalg', 'RSA', '-keysize', '4096',
    '-validity', '10000', '-storepass', password, '-keypass', password, '-dname', 'CN=PECETE release']);
  if (r.code !== 0) throw new Error(r.code === 127 ? 'keytool lipsește: instalează un JDK (de ex. OpenJDK 21).' : r.err || r.out);
  writeFileSync(androidMeta(), JSON.stringify({ alias, password }), { mode: 0o600 }); secure(androidMeta()); secure(jksPath());
  return androidState();
}

async function putFile(repo, path, content, addMsg, updMsg, opt = {}) {
  const q = opt.branch ? `?ref=${encodeURIComponent(opt.branch)}` : '';
  const existing = await gh(['api', `repos/${repo}/contents/${path}${q}`, '-q', '.sha']);
  const person = { name: GIT_NAME, email: GIT_EMAIL };
  const has = existing.code === 0 && existing.out;
  const body = { message: has ? updMsg : addMsg, content: Buffer.from(content).toString('base64'), committer: person, author: person };
  if (has) body.sha = existing.out;
  if (opt.branch) body.branch = opt.branch;
  const r = await gh(['api', '-X', 'PUT', `repos/${repo}/contents/${path}`, '--input', '-'], { input: JSON.stringify(body) });
  if (r.code !== 0) {
    const hint = /workflow/i.test(r.err) ? ' Rulează: gh auth refresh -s workflow' : '';
    throw new Error((r.err || r.out).split('\n')[0] + hint);
  }
}

const SETTINGS_FILE = () => join(HOME, 'settings.json');
const DEFAULT_SET = { perAppKeys: true, pin: true, environment: false, prMode: false, dependabot: true };
const loadSettings = () => { try { return { ...DEFAULT_SET, ...JSON.parse(readFileSync(SETTINGS_FILE(), 'utf8')) }; } catch { return { ...DEFAULT_SET }; } };
const saveSettings = (o) => { const n = { ...loadSettings() }; for (const k of Object.keys(DEFAULT_SET)) if (typeof o?.[k] === 'boolean') n[k] = o[k]; mkdirSync(HOME, { recursive: true }); writeFileSync(SETTINGS_FILE(), JSON.stringify(n, null, 1)); secure(SETTINGS_FILE()); return n; };
export const REG = new Registry(join(HOME, 'registry.json'));
export const JOURNAL = new Journal(join(HOME, 'journal.log'));
const notifyCfg = () => { try { return JSON.parse(readFileSync(join(HOME, 'notify.json'), 'utf8')); } catch { return {}; } };
const journal = (type, data) => { try { JOURNAL.add(type, data); } catch {} };
const PIN_CACHE = new Map();
async function workflowContent(file, S, notes) {
  let c = readFileSync(file, 'utf8');
  if (S.pin) {
    const r = await pinWorkflow(c, (a) => gh(a), PIN_CACHE);
    c = r.content; if (r.failed.length) notes.push(`Nu am putut fixa pe SHA: ${r.failed.join(', ')} (rămân pe etichetă)`); else if (r.pinned.length) notes.push(`${r.pinned.length} acțiuni fixate pe SHA`);
  }
  return c;
}
const ENV_NAME = 'pecete-signing';
async function putWorkflow(repo, S, notes, opt = {}) {
  let c = await workflowContent(join(here, '..', 'templates', 'pecete-sign.yml'), S, notes);
  if (S.environment) c = c.replace(/(\n  sign:\n    runs-on: [^\n]+\n)/, `$1    environment: ${ENV_NAME}\n`);
  await putFile(repo, WORKFLOW_PATH, c, 'Adaugă semnarea automată PECETE', 'Actualizează semnarea PECETE', opt);
  if (S.dependabot) {
    const has = await gh(['api', `repos/${repo}/contents/.github/dependabot.yml${opt.branch ? '?ref=' + encodeURIComponent(opt.branch) : ''}`, '-q', '.sha']);
    if (has.code !== 0 || !has.out) await putFile(repo, '.github/dependabot.yml', DEPENDABOT, 'Adaugă Dependabot pentru acțiunile GitHub', 'Actualizează Dependabot', opt);
    else notes.push('dependabot.yml există deja: l-am lăsat neschimbat');
  }
}

export function renderInstaller(kind, repo, pubPem) {
  const tpl = readFileSync(join(here, '..', 'templates', kind === 'sh' ? 'install.sh.tpl' : 'install.ps1.tpl'), 'utf8');
  const pub = (pubPem || readFileSync(pubPath(), 'utf8')).trim();
  return tpl.replaceAll('__REPO__', repo).replaceAll('__APP__', repo.split('/')[1].toLowerCase()).replaceAll('__PUBKEY__', pub);
}

async function putInstallers(repo, pubPem, opt = {}) {
  await putFile(repo, '.pecete/install.sh', renderInstaller('sh', repo, pubPem), 'Adaugă instalator PECETE (Linux/macOS)', 'Actualizează instalatorul PECETE (Linux/macOS)', opt);
  await putFile(repo, '.pecete/install.ps1', renderInstaller('ps1', repo, pubPem), 'Adaugă instalator PECETE (Windows)', 'Actualizează instalatorul PECETE (Windows)', opt);
}

async function setSecret(repo, name, value, env) {
  const r = await gh(['secret', 'set', name, '-R', repo, ...(env ? ['--env', env] : [])], { input: value });
  if (r.code !== 0) throw new Error(`${name}: ${(r.err || r.out).split('\n')[0]}`);
}

/** Creează (idempotent) mediul cu aprobare manuală; true dacă planul GitHub îl acceptă. */
async function ensureEnvironment(repo) {
  const me = await gh(['api', 'user', '-q', '.id']);
  const body = /^\d+$/.test(me.out) ? { reviewers: [{ type: 'User', id: +me.out }] } : {};
  const r = await gh(['api', '-X', 'PUT', `repos/${repo}/environments/${ENV_NAME}`, '--input', '-'], { input: JSON.stringify(body) });
  return r.code === 0;
}

async function openPr(repo, branch, notes) {
  const r = await gh(['api', '-X', 'POST', `repos/${repo}/pulls`, '--input', '-'], { input: JSON.stringify({ title: 'Adaugă semnarea și publicarea PECETE', head: branch, base: notes.base, body: 'Modificări generate de PECETE (workflow-uri, instalatoare, Dependabot). Citește diferențele și îmbină-le când ești mulțumit.' }) });
  if (r.code === 0) { try { return JSON.parse(r.out).html_url; } catch { return ''; } }
  if (/already exists/i.test(r.err + r.out)) return '(cerere de îmbinare existentă)';
  throw new Error((r.err || r.out).split('\n')[0]);
}

async function install(repo, opts, emit) {
  const step = (s, ok, msg) => emit({ repo, step: s, ok, msg });
  const S = loadSettings(), notes = [];
  let opt = {}, branch = '';
  let master;
  try { master = masterPem(); } catch (e) { step('cheie', false, e.message); return false; }
  if (S.prMode) {
    const d = await gh(['api', `repos/${repo}`, '-q', '.default_branch']);
    if (d.code !== 0 || !d.out) { step('ramură', false, (d.err || d.out).split('\n')[0] || 'Nu găsesc ramura implicită'); return false; }
    notes.base = d.out; branch = 'pecete/setup';
    const sha = await gh(['api', `repos/${repo}/git/ref/heads/${d.out}`, '-q', '.object.sha']);
    if (sha.code !== 0) { step('ramură', false, (sha.err || sha.out).split('\n')[0]); return false; }
    const mk = await gh(['api', '-X', 'POST', `repos/${repo}/git/refs`, '-f', `ref=refs/heads/${branch}`, '-f', `sha=${sha.out}`]);
    if (mk.code !== 0 && !/already exists/i.test(mk.err + mk.out)) { step('ramură', false, (mk.err || mk.out).split('\n')[0]); return false; }
    opt = { branch };
  }
  let env = null;
  if (S.environment) {
    if (await ensureEnvironment(repo)) env = ENV_NAME; else notes.push('Aprobarea manuală nu este disponibilă pe planul acestui depozit; secretele rămân la nivel de depozit');
  }
  if (!env) S.environment = false;
  let dk = null, pubForInstaller;
  try {
    if (S.perAppKeys) { dk = REG.ensure(master, repo); pubForInstaller = dk.pubPem; }
    await putWorkflow(repo, S, notes, opt);
    step('workflow', true, 'Workflow scris' + (branch ? ` pe ramura ${branch}` : '') + (notes.length ? ' · ' + notes.join(' · ') : ''));
  } catch (e) { step('workflow', false, e.message); return false; }
  try {
    await setSecret(repo, 'PECETE_KEY', dk ? dk.privPem : master, env);
    step('cheie', true, dk ? `Cheie proprie aplicației (amprentă ${dk.keyId}, epoca ${dk.epoch}) trimisă ca secret${env ? ' în mediul cu aprobare' : ''}` : 'Cheia principală trimisă ca secret (o scurgere ar afecta toate aplicațiile)');
  } catch (e) { step('cheie', false, e.message); return false; }
  if (opts.android && androidState().exists) {
    try {
      const meta = androidMetaObj();
      await setSecret(repo, 'ANDROID_KEYSTORE_B64', readFileSync(jksPath()).toString('base64'), env);
      await setSecret(repo, 'ANDROID_KEYSTORE_PASSWORD', meta.password, env);
      await setSecret(repo, 'ANDROID_KEY_ALIAS', meta.alias, env);
      step('android', true, 'Cheia Android trimisă ca secret');
    } catch (e) { step('android', false, e.message); return false; }
  }
  if (opts.installers) {
    try {
      await putInstallers(repo, pubForInstaller, opt);
      const kid = dk ? dk.keyId : keyState().id;
      step('instalatoare', true, `Instalare verificată cu amprenta fixată: curl -fsSL https://raw.githubusercontent.com/${repo}/HEAD/.pecete/install.sh | PECETE_KEYID=${kid} sh   ·   $env:PECETE_KEYID='${kid}'; irm https://raw.githubusercontent.com/${repo}/HEAD/.pecete/install.ps1 | iex`);
    } catch (e) { step('instalatoare', false, e.message); }
  }
  if (branch) {
    try { const url = await openPr(repo, branch, notes); step('cerere de îmbinare', true, `Deschisă: ${url}. Semnarea pornește după ce o îmbini.`); }
    catch (e) { step('cerere de îmbinare', false, e.message); return false; }
  } else if (opts.runNow) {
    await new Promise((r) => setTimeout(r, 2500));
    const r = await gh(['workflow', 'run', 'pecete-sign.yml', '-R', repo]);
    step('rulare', r.code === 0, r.code === 0 ? 'Semnarea ultimei versiuni a pornit' : (r.err || r.out).split('\n')[0]);
  }
  journal('install', { repo, keyId: dk?.keyId, pr: !!branch, env: !!env });
  return true;
}

const STORES = JSON.parse(readFileSync(join(here, 'stores.json'), 'utf8'));

async function publish(body, emit) {
  const secretsIn = body.secrets || {};
  const repos = Array.isArray(body.repos) ? body.repos.slice(0, 300) : [];
  let ok = 0;
  for (const item of repos) {
    const repo = item.repo; let good = true;
    const chosen = STORES.filter((s) => (item.stores || []).includes(s.id));
    const step = (st, o, msg) => { if (!o) good = false; emit({ repo, step: st, ok: o, msg }); };
    const templates = [...new Set(chosen.flatMap((s) => s.templates))];
    const allowedSecrets = new Set(chosen.flatMap((s) => s.secrets.map((x) => x.name)));
    const allowedVars = new Set(chosen.flatMap((s) => s.vars.map((x) => x.name)));
    for (const t of templates) {
      try {
        const pn = []; const content = await workflowContent(join(here, '..', 'templates', 'publish', t), loadSettings(), pn);
        await putFile(repo, `.github/workflows/pecete-publish-${t}`, content, `Adaugă publicarea PECETE (${t})`, `Actualizează publicarea PECETE (${t})`);
        step('workflow', true, `Workflow pecete-publish-${t}`);
      } catch (e) { step('workflow', false, `${t}: ${e.message}`); }
    }
    for (const [k, v] of Object.entries(secretsIn)) {
      if (!allowedSecrets.has(k) || !String(v).trim()) continue;
      try { await setSecret(repo, k, String(v)); step('secret', true, `Secret ${k}`); }
      catch (e) { step('secret', false, `${k}: ${e.message}`); }
    }
    for (const [k, v] of Object.entries(item.vars || {})) {
      if (!allowedVars.has(k) || !String(v).trim()) continue;
      const r = await gh(['variable', 'set', k, '-R', repo, '--body', String(v).trim()]);
      step('variabilă', r.code === 0, r.code === 0 ? `Variabila ${k}` : `${k}: ${String(r.err || r.out).split('\n')[0]}`);
    }
    if (!templates.length) step('info', true, 'Fără workflow de instalat pentru magazinele alese (doar pași manuali)');
    if (good) ok++;
    emit({ repo, step: 'gata', ok: good });
  }
  emit({ step: 'final', ok: ok === repos.length, done: ok, total: repos.length });
}

import { Vault, generatePassword } from '../vault.mjs';
import { rank } from '../score.mjs';
import { Rollout, buildPlan, executeTick, DEFAULT_SETTINGS, storesFor, reconcile } from '../rollout.mjs';
const VAULT = new Vault(join(HOME, 'vault.enc'));
const ACC = () => join(HOME, 'accounts.json');
const loadAcc = () => { try { return JSON.parse(readFileSync(ACC(), 'utf8')); } catch { return { profile: {}, done: {} }; } };

async function auditRepos(repos, emit) {
  const { audit, report, applyFixes, repairPrompt } = await import('../audit.mjs');
  const { mkdtempSync, rmSync } = await import('node:fs');
  const { tmpdir } = await import('node:os');
  const out = join(HOME, 'audits'); mkdirSync(out, { recursive: true });
  for (const item of repos.slice(0, 300)) {
    const repo = item.repo, name = repo.split('/')[1];
    const tmp = mkdtempSync(join(tmpdir(), 'pecete-audit-'));
    try {
      const c = await gh(['repo', 'clone', repo, join(tmp, name), '--', '--depth', '1', '-q']);
      if (c.code !== 0) { emit({ repo, step: 'audit', ok: false, msg: `Clonare eșuată: ${String(c.err || c.out).split('\n')[0]}` }); continue; }
      const dir = join(tmp, name);
      const res = audit(dir);
      const { fingerprint } = await import('../similarity.mjs');
      const fp = fingerprint(dir, res.facts?.readme || ''); mkdirSync(join(HOME, 'fp'), { recursive: true }); writeFileSync(join(HOME, 'fp', name + '.json'), JSON.stringify(fp)); secure(join(HOME, 'fp', name + '.json'));
      writeFileSync(join(out, name + '.md'), report(name, res));
      writeFileSync(join(out, name + '.prompt.md'), repairPrompt(name, res));
      const n = (s) => res.findings.filter((f) => f.sev === s).length;
      writeFileSync(join(out, name + '.json'), JSON.stringify({ at: new Date().toISOString(), blocante: n('blocant'), avertismente: n('avertisment'), sugestii: n('sugestie'), kind: res.kind, findings: res.findings.map((f) => ({ sev: f.sev, msg: f.msg, stores: f.stores })), facts: res.facts, native: (fp.native || []).length }));
      emit({ repo, step: 'audit', ok: n('blocant') === 0, msg: `${n('blocant')} blocante, ${n('avertisment')} avertismente, ${n('sugestie')} sugestii`, findings: res.findings.map((f) => ({ sev: f.sev, msg: f.msg, stores: f.stores, fix: !!f.fix })) });
    } catch (e) { emit({ repo, step: 'audit', ok: false, msg: e.message }); }
    finally { try { rmSync(tmp, { recursive: true, force: true }); } catch {} }
  }
  emit({ step: 'final', ok: true, dir: out });
}


/* ---------- ghid pas-cu-pas ---------- */
const GUIDES = JSON.parse(readFileSync(join(here, 'guides.json'), 'utf8'));
const RO = new Rollout(join(HOME, 'rollout.json'), join(HOME, 'HALT'));
const autoStores = () => Object.fromEntries(STORES.filter((x) => x.templates.length).map((x) => [x.id, x.templates]));
function rolloutState() {
  RO.s = RO._load();
  const items = Object.values(RO.s.items).sort((a, b) => a.date.localeCompare(b.date));
  return { has: !!RO.s.plan, halted: RO.killSwitch(), haltReason: RO.s.haltReason || '', progress: RO.progress(), health: RO.health(), summary: RO.s.plan?.summary || {}, endDay: RO.s.plan?.endDay, settings: RO.s.plan?.settings || DEFAULT_SETTINGS, items, auto: Object.keys(autoStores()) };
}
/** Atașează asemănarea (din ultima analiză) și semnalele native fiecărei aplicații, înainte de clasament/plan. */
function withSimilarity(apps) {
  let sim = null; try { sim = JSON.parse(readFileSync(join(HOME, 'similarity.json'), 'utf8')); } catch {}
  for (const a of apps) {
    const n = String(a.repo).split('/')[1], per = sim?.per?.[n];
    if (per) { a.sim = per.max; a.simWith = per.with; a.common = per.common; }
    const nat = sim?.native?.[n]; if (nat != null && a.kind === 'html' && nat >= 3) a.native = true;
  }
  return apps;
}
const tplFile = (t) => `pecete-publish-${t}`;
const tplName = (t) => { try { return /^name:\s*(.+)$/m.exec(readFileSync(join(here, '..', 'templates', 'publish', t), 'utf8'))?.[1].trim(); } catch { return null; } };

function buildGuide(id) {
  const st = STORES.find((x) => x.id === id); if (!st) return null;
  const steps = [
    { id: 'audit', title: 'Auditul aplicației fără probleme blocante', text: 'Rulează auditul de la pasul 5 și repară ce e marcat „blocant”. Raportul și promptul de reparații sunt în ~/.pecete/audits.', auto: 'audit' },
    { id: 'release', title: 'Există un release GitHub cu fișierele aplicației', text: 'Publică un release cu fișierele pentru fiecare platformă. PECETE le semnează automat, iar magazinele le iau de acolo.', auto: 'release' },
    { id: 'account', title: `Cont creat pe ${st.name}`, text: st.account || '', link: st.signup, linkLabel: 'Deschide pagina de înscriere', auto: 'account' },
  ];
  let pre = GUIDES[id]?.pre || st.manual.map((m, i) => ({ id: 'n' + i, title: m.length > 90 ? m.slice(0, 87) + '…' : m, text: m.length > 90 ? m : '' }));
  const ACCT = new Set(['center', 'console', 'enroll', 'dev', 'seller', 'account', 'gitlab', 'direct']);
  const merged = pre.filter((p) => ACCT.has(p.id)); pre = pre.filter((p) => !ACCT.has(p.id));
  if (merged.length) steps[2].text = [steps[2].text, ...merged.map((m) => m.text)].filter(Boolean).join(' ');
  for (const p of pre) steps.push({ ...p, manual: true });
  if (st.templates.length) {
    steps.push({ id: 'config', title: 'Instalează workflow-ul și datele de acces', text: 'Completează câmpurile de mai jos. Secretele ajung criptate în GitHub, iar workflow-ul se adaugă în depozit.', auto: 'config', form: true });
    steps.push({ id: 'run', title: 'Pornește o publicare de probă', text: 'Rulează workflow-ul o dată. Pașii care lipsesc din configurare sunt sărit și afișați ca notă în jurnalul rulării.', auto: 'ran', action: 'run' });
    steps.push({ id: 'ok', title: 'Ultima rulare s-a încheiat cu succes', text: 'Dacă a eșuat, deschide jurnalul rulării în GitHub Actions; cele mai frecvente cauze sunt un secret lipsă sau prima versiune netrimisă manual.', auto: 'lastok' });
  } else steps.push({ id: 'done', title: 'Aplicația este publicată și verificată', text: 'Deschide pagina aplicației în magazin și verifică versiunea, descrierea și capturile de ecran.', manual: true });
  return { store: { id: st.id, name: st.name, cost: st.cost, signup: st.signup, templates: st.templates, secrets: st.secrets, vars: st.vars, notes: GUIDES[id] ? st.manual : [] }, steps };
}

async function repoFacts(repo) {
  const f = { release: null, secrets: new Set(), vars: new Set(), workflows: new Set(), runs: [] };
  const [rel, sec, vr, wf, runs] = await Promise.all([
    ghJson(['release', 'view', '-R', repo, '--json', 'tagName']),
    ghJson(['secret', 'list', '-R', repo, '--json', 'name']),
    ghJson(['variable', 'list', '-R', repo, '--json', 'name']),
    ghJson(['api', `repos/${repo}/contents/.github/workflows`]),
    ghJson(['run', 'list', '-R', repo, '-L', '60', '--json', 'workflowName,conclusion,status,createdAt']),
  ]);
  if (rel.data) f.release = rel.data.tagName;
  if (sec.data) sec.data.forEach((x) => f.secrets.add(x.name));
  if (vr.data) vr.data.forEach((x) => f.vars.add(x.name));
  if (Array.isArray(wf.data)) wf.data.forEach((x) => f.workflows.add(x.name));
  if (Array.isArray(runs.data)) f.runs = runs.data;
  return f;
}

function evalGuide(repo, id, facts) {
  const g = buildGuide(id); if (!g) return null;
  const acc = loadAcc(); const tick = acc.guide || {};
  const name = repo.split('/')[1];
  let audit = null; try { audit = JSON.parse(readFileSync(join(HOME, 'audits', name + '.json'), 'utf8')); } catch {}
  const st = g.store;
  const missingS = st.secrets.filter((x) => !x.optional).map((x) => x.name).filter((n) => !facts.secrets.has(n));
  const missingV = st.vars.filter((x) => !x.optional).map((x) => x.name).filter((n) => !facts.vars.has(n));
  const missingW = st.templates.filter((t) => !facts.workflows.has(tplFile(t)));
  const runsOf = (t) => facts.runs.filter((r) => r.workflowName === tplName(t));
  const out = g.steps.map((s) => {
    let state = 'todo', detail = '';
    if (s.auto === 'audit') { if (!audit) detail = 'Auditul nu a rulat încă.'; else if (audit.blocante) detail = `${audit.blocante} probleme blocante.`; else state = 'done'; }
    else if (s.auto === 'release') { if (facts.release) { state = 'done'; detail = facts.release; } else detail = 'Nu există niciun release.'; }
    else if (s.auto === 'account') { state = acc.done?.[id] ? 'done' : 'todo'; }
    else if (s.auto === 'config') { const m = [...missingW.map((w) => tplFile(w)), ...missingS, ...missingV]; if (!m.length) state = 'done'; else detail = 'Lipsesc: ' + m.join(', '); }
    else if (s.auto === 'ran') { const all = st.templates.every((t) => runsOf(t).length); if (all) state = 'done'; else detail = 'Nicio rulare încă.'; }
    else if (s.auto === 'lastok') { const last = st.templates.map((t) => runsOf(t)[0]); if (last.length && last.every((r) => r && r.conclusion === 'success')) state = 'done'; else { const bad = last.find((r) => r && r.status === 'completed' && r.conclusion !== 'success'); detail = bad ? 'Ultima rulare: ' + bad.conclusion : 'Încă nicio rulare reușită.'; } }
    else if (s.manual) state = tick[`${repo}|${id}|${s.id}`] ? 'done' : 'todo';
    return { id: s.id, state, detail };
  });
  const next = out.find((x) => x.state !== 'done');
  return { steps: out, done: out.filter((x) => x.state === 'done').length, total: out.length, next: next ? next.id : null };
}

function readBody(req, limit = 1e6) {
  return new Promise((resolve, reject) => {
    let b = '';
    let dead = false;
    req.on('data', (d) => { b += d; if (b.length > limit && !dead) { dead = true; req.destroy(); reject(Object.assign(new Error('Cerere prea mare'), { code: 'BAD' })); } });
    req.on('end', () => { if (dead) return; try { const o = b ? JSON.parse(b) : {}; checkBody(o); resolve(o); } catch (e) { e.code === 'BAD' ? reject(e) : resolve({}); } });
  });
}

const ctx = { putFile, workflowContent, HOME, here, gh, REG, JOURNAL, MEM, loadSettings, saveSettings, notifyCfg, journal, keyState, masterPem, lockKeys, armLock, badRepo, install, loadAcc, RO, STORES, rolloutState };
RO.onEvent = (ev) => {
  journal('rollout:' + ev.type, { repo: ev.repo, store: ev.store, outcome: ev.outcome, msg: ev.msg || ev.reason });
  if (ev.type === 'halt' || ev.type === 'dispatch_failed' || (ev.type === 'record' && ['rejected', 'warning'].includes(ev.outcome))) notify(notifyCfg(), 'PECETE: ' + (ev.outcome || ev.type), `${ev.repo || ''} ${ev.store || ''} ${ev.msg || ev.reason || ''}`.trim()).catch(() => {});
};

export function start({ port = 7733, open = true } = {}) {
  const server = createServer(async (req, res) => {
    const url = new URL(req.url, 'http://x');
    const host = req.headers.host || '';
    if (!/^(127\.0\.0\.1|localhost):\d+$/.test(host) && !(FWD_HOST_RE && FWD_HOST_RE.test(host))) { res.writeHead(403).end('host'); return; }
    const json = (code, obj) => {
      // dacă răspunsul în flux a început deja, nu mai putem schimba antetele: închidem curat (altfel procesul s-ar opri)
      if (res.headersSent) { try { if (!res.writableEnded) { res.write(JSON.stringify({ error: (obj && obj.error) || 'eroare' }) + '\n'); res.end(); } } catch { /* conexiune închisă */ } return; }
      res.writeHead(code, { 'content-type': 'application/json' }); res.end(JSON.stringify(obj));
    };

    if (req.method === 'GET' && url.pathname === '/') {
      const k = url.searchParams.get('k');
      if (k) { // prima vizită: schimbă cheia de lansare cu un cookie de sesiune
        if (!launchUsed && safeEq(k, LAUNCH)) { launchUsed = true; res.writeHead(302, { location: '/', 'set-cookie': `pecete=${SESSION}; HttpOnly; SameSite=Strict; Path=/`, 'cache-control': 'no-store' }); res.end(); return; }
        res.writeHead(403, { 'content-type': 'text/plain; charset=utf-8' }).end('Cheia de lansare a fost deja folosită. Repornește PECETE pentru o sesiune nouă.'); return;
      }
      if (!cookieOk(req)) { res.writeHead(403, { 'content-type': 'text/plain; charset=utf-8' }).end('Deschide adresa afișată în terminal la pornirea PECETE (conține o cheie de lansare).'); return; }
      const nonce = randomBytes(12).toString('base64');
      const html = readFileSync(join(here, 'index.html'), 'utf8').replace('__TOKEN__', TOKEN).replace('<script>', `<script nonce="${nonce}">`);
      res.writeHead(200, { 'content-type': 'text/html; charset=utf-8', 'cache-control': 'no-store', 'x-frame-options': 'DENY', 'x-content-type-options': 'nosniff', 'referrer-policy': 'no-referrer',
        'content-security-policy': `default-src 'none'; script-src 'nonce-${nonce}'; style-src 'unsafe-inline'; img-src 'self' data:; connect-src 'self'; base-uri 'none'; form-action 'none'; frame-ancestors 'none'` });
      res.end(html); return;
    }
    if (!url.pathname.startsWith('/api/')) { res.writeHead(404).end(); return; }
    if (!safeEq(req.headers['x-pecete'], TOKEN) || !cookieOk(req)) { json(403, { error: 'jeton invalid' }); return; }

    try {
      { const x = await handleExtras(ctx, { url, req, res, json, readBody }); if (x !== false) return; }
      { const x = await handleExtras2(ctx, { url, req, res, json, readBody }); if (x !== false) return; }
      { const x = await handleExtras3(ctx, { url, req, res, json, readBody }); if (x !== false) return; }
      if (url.pathname === '/api/state') return json(200, await state());
      if (url.pathname === '/api/repos') {
        let owner = url.searchParams.get('owner') || '';
        if (owner && !/^[A-Za-z0-9][A-Za-z0-9-]{0,38}$/.test(owner)) return json(400, { error: 'Nume de proprietar invalid' });
        if (!owner) owner = (await gh(['api', 'user', '-q', '.login'])).out;
        const r = await ghJson(['repo', 'list', owner, '--limit', '300', '--json',
          'name,nameWithOwner,isPrivate,isArchived,isFork,pushedAt,description']);
        return r.error ? json(502, { error: r.error }) : json(200, { owner, repos: r.data });
      }
      if (url.pathname === '/api/inspect') { const r = url.searchParams.get('repo') || ''; if (badRepo(r)) return json(400, { error: 'Nume de depozit invalid' }); return json(200, await inspect(r)); }
      if (req.method === 'POST' && url.pathname === '/api/key') return json(200, generateKey());
      if (req.method === 'POST' && url.pathname === '/api/android') {
        try { return json(200, await generateAndroid()); } catch (e) { return json(500, { error: e.message }); }
      }
      if (url.pathname === '/api/stores') return json(200, STORES);
      if (req.method === 'GET' && url.pathname === '/api/accounts') return json(200, loadAcc());
      if (req.method === 'POST' && url.pathname === '/api/accounts') {
        const b = await readBody(req); const cur = loadAcc();
        const clean = (o) => Object.fromEntries(Object.entries(o || {}).slice(0, 60).map(([k, v]) => [String(k).slice(0, 60), typeof v === 'boolean' ? v : String(v).slice(0, 300)]));
        const next = { profile: b.profile ? clean(b.profile) : cur.profile, done: b.done ? clean(b.done) : cur.done, guide: cur.guide || {} };
        mkdirSync(HOME, { recursive: true }); writeFileSync(ACC(), JSON.stringify(next, null, 2)); secure(ACC());
        return json(200, next);
      }
      if (url.pathname.startsWith('/api/vault/')) {
        const op = url.pathname.slice('/api/vault/'.length);
        try {
          if (op === 'status') return json(200, { exists: VAULT.exists(), unlocked: VAULT.unlocked });
          if (req.method !== 'POST') return json(405, { error: 'Metodă nepermisă' });
          const b = await readBody(req);
          if (op === 'init') { VAULT.init(b.pass); return json(200, { ok: true }); }
          if (op === 'unlock') {
            if (Date.now() < vaultLockUntil) return json(429, { error: `Prea multe încercări. Așteaptă ${Math.ceil((vaultLockUntil - Date.now()) / 1000)} s.` });
            try { VAULT.unlock(String(b.pass || '')); vaultFails = 0; return json(200, { ok: true }); }
            catch (e) { if (++vaultFails >= 5) vaultLockUntil = Date.now() + Math.min(3600, 30 * 2 ** (vaultFails - 5)) * 1000; throw e; }
          }
          if (op === 'lock') { VAULT.lock(); return json(200, { ok: true }); }
          if (op === 'list') return json(200, { entries: VAULT.list() });
          if (op === 'secret') return json(200, { value: VAULT.get(b.id, b.field) });
          if (op === 'code') return json(200, VAULT.code(b.id));
          if (op === 'put') return json(200, { id: VAULT.put(b.entry || {}) });
          if (op === 'delete') { VAULT.remove(b.id); return json(200, { ok: true }); }
          if (op === 'gen') return json(200, { value: generatePassword(Math.min(64, Math.max(12, +b.len || 24))) });
          if (op === 'passwd') { VAULT.changePassphrase(String(b.old || ''), String(b.next || '')); return json(200, { ok: true }); }
          return json(404, { error: 'Operație necunoscută' });
        } catch (e) { return json(400, { error: e.message }); }
      }
      if (url.pathname === '/api/guide') { const g = buildGuide(url.searchParams.get('store')); return g ? json(200, g) : json(404, { error: 'Magazin necunoscut' }); }
      if (req.method === 'POST' && url.pathname === '/api/guide/check') {
        const b = await readBody(req); const r = evalGuide(b.repo, b.store, await repoFacts(b.repo));
        return r ? json(200, r) : json(404, { error: 'Magazin necunoscut' });
      }
      if (req.method === 'POST' && url.pathname === '/api/guide/tick') {
        const b = await readBody(req); const a = loadAcc(); a.guide = a.guide || {};
        const k = `${b.repo}|${b.store}|${b.step}`; if (b.value) a.guide[k] = true; else delete a.guide[k];
        mkdirSync(HOME, { recursive: true }); writeFileSync(ACC(), JSON.stringify(a, null, 2)); secure(ACC());
        return json(200, { ok: true });
      }
      if (req.method === 'POST' && url.pathname === '/api/guide/run') {
        const b = await readBody(req); const st = STORES.find((x) => x.id === b.store);
        if (!st || !st.templates.length) return json(400, { error: 'Magazinul nu are workflow' });
        const res2 = [];
        for (const t of st.templates) { const r = await gh(['workflow', 'run', tplFile(t), '-R', b.repo]); res2.push({ workflow: tplFile(t), ok: r.code === 0, msg: r.code === 0 ? '' : String(r.err || r.out).split('\n')[0] }); }
        return json(200, { results: res2 });
      }
      if (req.method === 'POST' && url.pathname === '/api/guide/overview') {
        const b = await readBody(req);
        res.writeHead(200, { 'content-type': 'application/x-ndjson', 'cache-control': 'no-store' });
        for (const item of (Array.isArray(b.repos) ? b.repos : []).slice(0, 100)) {
          const facts = await repoFacts(item.repo);
          for (const st of STORES) {
            if (!st.signup || !st.kinds.includes(item.kind)) continue;
            const r = evalGuide(item.repo, st.id, facts);
            res.write(JSON.stringify({ repo: item.repo, store: st.id, name: st.name, done: r.done, total: r.total, next: r.next }) + '\n');
          }
        }
        return res.end();
      }
      if (url.pathname === '/api/rollout' && req.method === 'GET') return json(200, rolloutState());
      if (req.method === 'POST' && url.pathname === '/api/rollout/plan') {
        const b = await readBody(req);
        const apps = (Array.isArray(b.apps) ? b.apps : []).slice(0, 500).filter((a) => /^[\w.-]+\/[\w.-]+$/.test(a.repo || ''));
        if (!apps.length) return json(400, { error: 'Alege aplicațiile la pasul 3.' });
        const start = /^\d{4}-\d\d-\d\d$/.test(b.start || '') ? b.start : new Date().toISOString().slice(0, 10);
        for (const a of apps) { try { a.audit = JSON.parse(readFileSync(join(HOME, 'audits', a.repo.split('/')[1] + '.json'), 'utf8')); } catch {} }
        withSimilarity(apps);
        const plan = buildPlan(apps, start, b.settings || {});
        RO.s.kinds = { ...(RO.s.kinds || {}), ...Object.fromEntries(apps.map((a) => [a.repo, a.kind])) };
        RO.s.groups = { ...(RO.s.groups || {}), ...Object.fromEntries(apps.map((a) => [a.repo, a.group || a.kind])) };
        RO.setPlan(plan); return json(200, rolloutState());
      }
      if (req.method === 'POST' && url.pathname === '/api/rank') {
        const b = await readBody(req); const apps = (Array.isArray(b.apps) ? b.apps : []).slice(0, 500);
        for (const a of apps) { try { a.audit = JSON.parse(readFileSync(join(HOME, 'audits', String(a.repo).split('/')[1] + '.json'), 'utf8')); } catch {} }
        withSimilarity(apps);
        const ids = /^[\w-]+$/.test(b.store || '') ? [b.store] : [...new Set(apps.flatMap((a) => storesFor(a.kind, a.native)))];
        return json(200, Object.fromEntries(ids.map((id) => [id, rank(apps, id).map((r) => ({ repo: r.repo, score: r.score, reasons: r.reasons.slice(0, 4) }))])));
      }
      if (req.method === 'POST' && url.pathname === '/api/rollout/tick') {
        const b = await readBody(req);
        if (b.execute) { try { await reconcile(RO, { getRuns: async (repo, wf) => { const x = await gh(['run', 'list', '-R', repo, '--workflow', wf, '--limit', '5', '--json', 'status,conclusion,createdAt']); try { return JSON.parse(x.out); } catch { return []; } }, workflowsOf: (st) => (STORES.find((x) => x.id === st)?.templates || []).map(tplFile) }); } catch {} }
        const r = await executeTick(RO, { auto: autoStores(), execute: !!b.execute, runWorkflow: async (repo, tpl) => { const x = await gh(['workflow', 'run', tplFile(tpl), '-R', repo]); return { ok: x.code === 0, msg: String(x.err || x.out).split('\n')[0] }; } });
        return json(200, { tick: r, ...rolloutState() });
      }
      if (req.method === 'POST' && url.pathname === '/api/rollout/mark') {
        const b = await readBody(req);
        try { if (b.outcome === 'submitted') RO.markSubmitted(b.repo, b.store); else RO.record(b.repo, b.store, b.outcome, b.note || ''); } catch (e) { return json(400, { error: e.message }); }
        return json(200, rolloutState());
      }
      if (req.method === 'POST' && url.pathname === '/api/rollout/ack') { const b = await readBody(req); if (!/^[\w-]+$/.test(b.store || '')) return json(400, { error: 'Magazin invalid' }); RO.ack(b.store); return json(200, rolloutState()); }
      if (req.method === 'POST' && url.pathname === '/api/rollout/halt') { const b = await readBody(req); RO.halt(!!b.on, b.reason); return json(200, rolloutState()); }
      if (req.method === 'POST' && url.pathname === '/api/audit') {
        const body = await readBody(req);
        res.writeHead(200, { 'content-type': 'application/x-ndjson', 'cache-control': 'no-store' });
        await auditRepos(Array.isArray(body.repos) ? body.repos : [], (o) => res.write(JSON.stringify(o) + '\n'));
        return res.end();
      }
      if (req.method === 'POST' && url.pathname === '/api/publish') {
        const body = await readBody(req);
        res.writeHead(200, { 'content-type': 'application/x-ndjson', 'cache-control': 'no-store' });
        await publish(body, (o) => res.write(JSON.stringify(o) + '\n'));
        return res.end();
      }
      if (req.method === 'POST' && url.pathname === '/api/install') {
        const body = await readBody(req);
        if (!keyState().exists) return json(400, { error: 'Generează mai întâi cheia.' });
        res.writeHead(200, { 'content-type': 'application/x-ndjson', 'cache-control': 'no-store' });
        const emit = (o) => res.write(JSON.stringify(o) + '\n');
        const repos = Array.isArray(body.repos) ? body.repos.slice(0, 300) : [];
        let ok = 0;
        for (const item of repos) {
          const good = await install(item.repo, { android: !!item.android, runNow: !!body.runNow, installers: !!body.installers }, emit);
          emit({ repo: item.repo, step: 'gata', ok: good });
          if (good) ok++;
        }
        emit({ step: 'final', ok: ok === repos.length, done: ok, total: repos.length });
        return res.end();
      }
      json(404, { error: 'necunoscut' });
    } catch (e) { if (e.code === 'BAD') return json(400, { error: e.message }); json(500, { error: String(e.message || e) }); }
  });

  // verificare periodică de sănătate (cât timp interfața rulează): notifică doar când apare o problemă nouă
  const healthEveryMs = Number(process.env.PECETE_HEALTH_MS) || 6 * 3600e3;
  const tick = () => { try { const r = runHealth({ home: HOME, root: join(here, '..'), tz: loadSettings().tz }); const sig = r.problems.map((p) => p.id + p.sev).sort().join('|'); let last = ''; try { last = readFileSync(join(HOME, 'health-last.txt'), 'utf8'); } catch {} if (sig && sig !== last) notify(notifyCfg(), 'PECETE: ' + (r.ok ? 'avertismente' : 'probleme grave'), r.problems.slice(0, 3).map((p) => p.msg).join(' · ')).catch(() => {}); try { writeFileSync(join(HOME, 'health-last.txt'), sig); } catch {} } catch {} };
  const ht = setInterval(tick, healthEveryMs); ht.unref(); setTimeout(tick, 15000).unref();

  const listen = (p) => server.listen(p, '127.0.0.1');
  server.on('error', (e) => { if (e.code === 'EADDRINUSE' && port !== 0) { port = 0; listen(0); } else throw e; });
  server.on('listening', () => {
    const base = `http://127.0.0.1:${server.address().port}/`, addr = base + '?k=' + LAUNCH;
    console.log(`PECETE rulează la ${addr}\nAdresa se poate folosi o singură dată. Oprește cu Ctrl+C.`);
    if (FWD_HOST_RE) console.log(`În Codespaces (de pe telefon sau tabletă), deschide în browser adresa de port redirecționat: https://${process.env.CODESPACE_NAME}-${server.address().port}.${process.env.GITHUB_CODESPACES_PORT_FORWARDING_DOMAIN}/?k=${LAUNCH}`);
    if (open) {
      const [c, ...a] = process.platform === 'darwin' ? ['open', addr] : process.platform === 'win32' ? ['cmd', '/c', 'start', '', addr] : ['xdg-open', addr];
      spawn(c, a, { stdio: 'ignore', detached: true }).on('error', () => {}).unref();
    }
  });
  listen(port);
  return server;
}
