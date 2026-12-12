#!/usr/bin/env node
// SPDX-License-Identifier: Apache-2.0
// PECETE — semnare proprie de release, fără dependențe (Node >= 24 recomandat, merge și pe 22).
//
//   node pecete.mjs keygen [--out DIR]
//   node pecete.mjs sign   [--key FILE] [--out DIR] FISIER...
//   node pecete.mjs verify --pub FILE DIR
//   node pecete.mjs audit  [--fix] [--json] [--out DIR] DIRECTOR   (audit înainte de publicare)
//   node pecete.mjs rank [--store ID] DIR...   (clasament după șansa de acceptare)
//   node pecete.mjs rollout status|tick [--execute]|halt|resume   (publicare etapizată)
//   node pecete.mjs gui    [--port N] [--no-open]   (interfață grafică locală)
//
// Cheia privată poate veni și din variabila de mediu PECETE_KEY (PEM), pentru CI.
// Rezultat: SHA256SUMS (compatibil `sha256sum -c`), SHA256SUMS.sig (Ed25519, base64), PECETE.json.

import { createHash, generateKeyPairSync, createPrivateKey, createPublicKey, sign, verify } from 'node:crypto';
import { readFileSync, writeFileSync, mkdirSync, existsSync, copyFileSync } from 'node:fs';
import { basename, join, resolve } from 'node:path';

const args = process.argv.slice(2);
const cmd = args.shift();

function opt(name, fallback) {
  const i = args.indexOf(name);
  if (i === -1) return fallback;
  const v = args[i + 1];
  args.splice(i, 2);
  return v;
}

const sha256 = (buf) => createHash('sha256').update(buf).digest('hex');
const keyId = (pubKey) =>
  sha256(pubKey.export({ type: 'spki', format: 'der' })).slice(0, 16);

function fail(msg) {
  console.error('EROARE: ' + msg);
  process.exit(1);
}

function keygen() {
  const out = resolve(opt('--out', '.'));
  mkdirSync(out, { recursive: true });
  const { publicKey, privateKey } = generateKeyPairSync('ed25519');
  const privPem = privateKey.export({ type: 'pkcs8', format: 'pem' });
  const pubPem = publicKey.export({ type: 'spki', format: 'pem' });
  const privPath = join(out, 'pecete.key');
  if (existsSync(privPath)) fail(`${privPath} există deja; nu îl suprascriu.`);
  writeFileSync(privPath, privPem, { mode: 0o600 });
  writeFileSync(join(out, 'pecete.pub'), pubPem);
  console.log(`Cheie generată. ID: ${keyId(publicKey)}`);
  console.log(`  privată (SECRETĂ, fă copie de siguranță): ${privPath}`);
  console.log(`  publică (se publică în repo și pe site):  ${join(out, 'pecete.pub')}`);
  console.log('Pentru GitHub: pune conținutul pecete.key în secretul PECETE_KEY.');
}

function loadPrivate() {
  const file = opt('--key');
  const pem = file ? readFileSync(file, 'utf8') : process.env.PECETE_KEY;
  if (!pem) fail('lipsește cheia: folosește --key FISIER sau variabila PECETE_KEY.');
  return createPrivateKey(pem);
}

function doSign() {
  const outDir = resolve(opt('--out', '.'));
  const priv = loadPrivate();
  const pub = createPublicKey(priv);
  const files = args.filter((f) => !['SHA256SUMS', 'SHA256SUMS.sig', 'PECETE.json'].includes(basename(f)));
  if (files.length === 0) fail('niciun fișier de semnat.');
  mkdirSync(outDir, { recursive: true });

  const entries = files
    .map((f) => ({ name: basename(f), hash: sha256(readFileSync(f)), path: f }))
    .sort((a, b) => (a.name < b.name ? -1 : a.name > b.name ? 1 : 0));
  const names = new Set();
  for (const e of entries) {
    if (names.has(e.name)) fail(`nume duplicat în lot: ${e.name}`);
    names.add(e.name);
  }

  const sums = entries.map((e) => `${e.hash}  ${e.name}`).join('\n') + '\n';
  const sig = sign(null, Buffer.from(sums), priv).toString('base64');
  writeFileSync(join(outDir, 'SHA256SUMS'), sums);
  writeFileSync(join(outDir, 'SHA256SUMS.sig'), sig + '\n');

  const env = process.env;
  const manifest = {
    tool: 'PECETE',
    algorithm: 'Ed25519 over SHA256SUMS',
    keyId: keyId(pub),
    createdAt: new Date().toISOString(),
    repository: env.GITHUB_REPOSITORY ?? null,
    commit: env.GITHUB_SHA ?? null,
    workflowRun: env.GITHUB_RUN_ID ?? null,
    files: entries.map((e) => ({ name: e.name, sha256: e.hash })),
  };
  writeFileSync(join(outDir, 'PECETE.json'), JSON.stringify(manifest, null, 2) + '\n');
  console.log(`Semnat ${entries.length} fișier(e) cu cheia ${manifest.keyId} în ${outDir}`);
}

function doVerify() {
  const pubFile = opt('--pub');
  if (!pubFile) fail('lipsește --pub FISIER.');
  const dir = resolve(args[0] ?? '.');
  const pub = createPublicKey(readFileSync(pubFile, 'utf8'));
  const sumsPath = join(dir, 'SHA256SUMS');
  const sigPath = join(dir, 'SHA256SUMS.sig');
  if (!existsSync(sumsPath) || !existsSync(sigPath)) fail('lipsesc SHA256SUMS sau SHA256SUMS.sig.');
  const sums = readFileSync(sumsPath);
  const sig = Buffer.from(readFileSync(sigPath, 'utf8').trim(), 'base64');
  if (!verify(null, sums, pub, sig)) fail('SEMNĂTURĂ INVALIDĂ (cheia nu corespunde sau lista a fost modificată).');
  let bad = 0;
  for (const line of sums.toString().trim().split('\n')) {
    const m = /^([0-9a-f]{64})  (.+)$/.exec(line);
    if (!m) fail(`linie invalidă în SHA256SUMS: ${line}`);
    const p = join(dir, m[2]);
    if (!existsSync(p)) { console.log(`LIPSĂ     ${m[2]}`); bad++; continue; }
    const ok = sha256(readFileSync(p)) === m[1];
    console.log(`${ok ? 'OK       ' : 'MODIFICAT'} ${m[2]}`);
    if (!ok) bad++;
  }
  if (bad) fail(`${bad} fișier(e) nu corespund.`);
  console.log(`Semnătură validă (cheia ${keyId(pub)}), toate fișierele corespund.`);
}

switch (cmd) {
  case 'keygen': keygen(); break;
  case 'sign': doSign(); break;
  case 'verify': doVerify(); break;
  case 'audit': {
    const { audit, report, applyFixes, repairPrompt } = await import('./audit.mjs');
    const fix = args.includes('--fix'), asJson = args.includes('--json');
    const outDir = opt('--out', null);
    const dir = resolve(args.filter((a) => !a.startsWith('--')).pop() || '.');
    if (!existsSync(dir)) fail('directorul nu există: ' + dir);
    const name = basename(dir);
    let res = audit(dir);
    const fixed = fix ? applyFixes(dir, name, res) : [];
    if (fix) res = audit(dir);
    if (asJson) console.log(JSON.stringify({ name, ...res, fixed }, null, 2));
    else { console.log(report(name, res)); if (fixed.length) console.log('Fișiere adăugate:\n- ' + fixed.join('\n- ')); }
    if (outDir) {
      mkdirSync(resolve(outDir), { recursive: true });
      writeFileSync(join(resolve(outDir), name + '.md'), report(name, res));
      writeFileSync(join(resolve(outDir), name + '.prompt.md'), repairPrompt(name, res));
    }
    process.exit(res.findings.some((f) => f.sev === 'blocant') ? 2 : 0);
  }
  case 'rank': {
    const { audit } = await import('./audit.mjs'); const { rank } = await import('./score.mjs'); const { storesFor } = await import('./rollout.mjs');
    const store = opt('--store', null); const dirs = args.filter((a, i) => !a.startsWith('--') && args[i - 1] !== '--store' && a !== 'rank');
    const apps = dirs.map((d) => { const r = audit(resolve(d)); const kind = r.kind.includes('android') ? 'android' : r.kind.includes('ios') ? 'ios' : r.kind.includes('extension') ? 'extension' : r.kind.includes('rust') ? 'rust' : r.kind.includes('html') ? 'html' : r.kind.includes('node') ? 'node' : 'other'; return { repo: basename(resolve(d)), kind, audit: r }; });
    const ids = store ? [store] : [...new Set(apps.flatMap((a) => storesFor(a.kind)))];
    for (const id of ids) { const rows = rank(apps, id); if (!rows.length) continue; console.log(`\n${id}`); for (const r of rows) console.log(`${String(r.score).padStart(4)}  ${r.repo}  ${r.reasons.slice(1, 3).join(' ')}`); }
    break;
  }
  case 'rollout': {
    const { Rollout, executeTick } = await import('./rollout.mjs');
    const { homedir } = await import('node:os'); const { spawnSync } = await import('node:child_process');
    const home = process.env.PECETE_HOME || join(homedir(), '.pecete');
    const R = new Rollout(join(home, 'rollout.json'), join(home, 'HALT'));
    const sub = args.find((a) => !a.startsWith('--')) || 'status';
    if (sub === 'halt') { R.halt(true, opt('--reason', 'oprire manuală')); console.log('Publicarea este OPRITĂ. Reia cu: pecete rollout resume'); break; }
    if (sub === 'resume') { try { (await import('node:fs')).unlinkSync(join(home, 'HALT')); } catch {} R.halt(false, 'reluat'); console.log('Publicarea este reluată.'); break; }
    if (sub === 'status') { console.log(JSON.stringify({ progres: R.progress(), sanatate: R.health(), oprit: R.killSwitch() }, null, 2)); break; }
    if (sub === 'tick') {
      const stores = JSON.parse(readFileSync(new URL('./gui/stores.json', import.meta.url), 'utf8'));
      const auto = Object.fromEntries(stores.filter((x) => x.templates?.length).map((x) => [x.id, x.templates]));
      const run = async (repo, tpl) => { const r = spawnSync('gh', ['workflow', 'run', 'pecete-publish-' + tpl, '-R', repo], { encoding: 'utf8' }); return { ok: r.status === 0, msg: String(r.stderr || r.stdout).split('\n')[0] }; };
      const r = await executeTick(R, { auto, runWorkflow: run, execute: args.includes('--execute') });
      console.log(r.note || `Azi (${r.day}): ${r.actions.filter((a) => a.action !== 'wait').length} acțiuni.`);
      for (const a of r.actions) console.log(`- ${a.action.padEnd(10)} ${a.store.padEnd(10)} ${a.repo}  ${a.reason || ''}`);
      break;
    }
    fail('Utilizare: pecete rollout status | tick [--execute] | halt [--reason T] | resume');
  }
  case 'health': { // pentru cron / Task Scheduler: cod de ieșire 1 dacă există probleme grave
    const { runHealth } = await import('./health.mjs'); const { dirname, join } = await import('node:path'); const { fileURLToPath } = await import('node:url'); const os = await import('node:os');
    const home = process.env.PECETE_HOME || join(os.homedir(), '.pecete'); const r = runHealth({ home, root: dirname(fileURLToPath(import.meta.url)) });
    if (args.includes('--json')) console.log(JSON.stringify(r, null, 1)); else { console.log(r.clean ? 'Totul este în regulă.' : r.problems.map((p) => `[${p.sev}] ${p.msg}`).join('\n')); }
    process.exit(r.ok ? 0 : 1);
  }
  case 'selfcheck': {
    const { selfCheck } = await import('./selfcheck.mjs'); const { dirname } = await import('node:path'); const { fileURLToPath } = await import('node:url');
    let pub = null; try { pub = (await import('node:fs')).readFileSync(process.argv[3] || '', 'utf8'); } catch {}
    const r = selfCheck(dirname(fileURLToPath(import.meta.url)), pub); console.log(JSON.stringify(r, null, 1)); process.exit(r.ok ? 0 : 1);
  }
  case 'manifest': { // pentru cine lansează kitul: scrie MANIFEST.sha256 (și semnătura, dacă dai calea cheii private)
    const { writeManifest } = await import('./selfcheck.mjs'); const { dirname } = await import('node:path'); const { fileURLToPath } = await import('node:url');
    const fs = await import('node:fs'); const n = writeManifest(dirname(fileURLToPath(import.meta.url)), process.argv[3] ? fs.readFileSync(process.argv[3], 'utf8') : null); console.log(`MANIFEST.sha256: ${n} fișiere`); break;
  }
  case 'gui': {
    const port = Number(opt('--port', '7733'));
    const noOpen = args.includes('--no-open');
    const { start } = await import('./gui/server.mjs');
    start({ port, open: !noOpen });
    break;
  }
  default:
    console.log('Utilizare: pecete.mjs keygen | sign | verify | gui  (vezi README.md)');
    process.exit(cmd ? 1 : 0);
}
