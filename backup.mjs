// SPDX-License-Identifier: Apache-2.0
// Copie de rezervă criptată (scrypt + AES-256-GCM) a întregii stări PECETE din ~/.pecete.
// Fără ea, pierderea calculatorului înseamnă pierderea cheii de semnare și a tuturor conturilor urmărite.
import { readdirSync, readFileSync, writeFileSync, mkdirSync, existsSync, statSync } from 'node:fs';
import { join, dirname } from 'node:path';
import { seal, unseal } from './seal.mjs';
import { secure } from './secure.mjs';

const SAFE = /^(?:[\w.-]+|audits\/[\w.-]+|fp\/[\w.-]+)$/;
const SKIP = /^(HALT|\.tmp.*)$/;

export function listState(home) {
  const out = [];
  const walk = (d, base) => { if (!existsSync(d)) return; for (const e of readdirSync(d, { withFileTypes: true })) {
    if (e.isSymbolicLink()) continue; const rel = base + e.name;
    if (e.isDirectory()) { if (['audits', 'fp'].includes(e.name) && !base) walk(join(d, e.name), rel + '/'); }
    else if (SAFE.test(rel) && !SKIP.test(e.name)) out.push(rel);
  } };
  walk(home, ''); return out;
}
export function makeBackup(home, pass) {
  const files = {}; let bytes = 0;
  for (const rel of listState(home)) { const b = readFileSync(join(home, rel)); bytes += b.length; if (bytes > 80e6) throw new Error('Starea depășește 80 MB.'); files[rel] = b.toString('base64'); }
  const payload = Buffer.from(JSON.stringify({ kind: 'pecete-backup', v: 1, at: new Date().toISOString(), files }));
  return { json: seal(payload, pass), count: Object.keys(files).length };
}
/** Decriptează și returnează lista; dacă apply=true scrie fișierele. Un fișier existent diferit e „conflict" și se suprascrie doar cu overwrite. */
export function restoreBackup(home, jsonText, pass, { apply = false, overwrite = false } = {}) {
  const o = JSON.parse(unseal(jsonText, pass).toString('utf8'));
  if (o.kind !== 'pecete-backup') throw new Error('Nu este o copie PECETE.');
  const plan = [];
  for (const [rel, b64] of Object.entries(o.files || {})) {
    if (!SAFE.test(rel) || rel.includes('..')) { plan.push({ rel, action: 'ignorat (nume nepermis)' }); continue; }
    const p = join(home, rel), data = Buffer.from(b64, 'base64'), exists = existsSync(p);
    const same = exists && Buffer.compare(readFileSync(p), data) === 0;
    plan.push({ rel, action: !exists ? 'nou' : same ? 'identic' : overwrite ? 'suprascris' : 'conflict' });
    if (apply && (!exists || (overwrite && !same))) { mkdirSync(dirname(p), { recursive: true }); writeFileSync(p, data); secure(p); }
  }
  return { at: o.at, plan };
}
