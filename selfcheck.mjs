// SPDX-License-Identifier: Apache-2.0
// Verifică integritatea kitului: MANIFEST.sha256 (generat la lansare) + semnătură opțională cu cheia ta.
import { readdirSync, readFileSync, writeFileSync, existsSync, statSync } from 'node:fs';
import { join, relative } from 'node:path';
import { createHash, sign as edSign, verify as edVerify, createPrivateKey, createPublicKey } from 'node:crypto';
const SKIPD = new Set(['.git', 'node_modules', 'examples', 'target']);
const sha = (b) => createHash('sha256').update(b).digest('hex');
function files(root, d = root, acc = []) { for (const e of readdirSync(d, { withFileTypes: true })) { if (e.isSymbolicLink() || SKIPD.has(e.name)) continue; const p = join(d, e.name); if (e.isDirectory()) files(root, p, acc); else if (!/^MANIFEST\.sha256(\.sig)?$/.test(e.name)) acc.push(relative(root, p).split('\\').join('/')); } return acc.sort(); }
export function writeManifest(root, privPem) {
  const lines = files(root).map((f) => `${sha(readFileSync(join(root, f)))}  ${f}`).join('\n') + '\n';
  writeFileSync(join(root, 'MANIFEST.sha256'), lines);
  if (privPem) writeFileSync(join(root, 'MANIFEST.sha256.sig'), edSign(null, Buffer.from(lines), createPrivateKey(privPem)).toString('base64'));
  return lines.trim().split('\n').length;
}
export function selfCheck(root, pubPem) {
  const mp = join(root, 'MANIFEST.sha256'); if (!existsSync(mp)) return { ok: false, error: 'Lipsește MANIFEST.sha256 (kit nelansat oficial).', changed: [], missing: [], extra: [] };
  const txt = readFileSync(mp, 'utf8'), want = new Map(txt.trim().split('\n').map((l) => { const m = /^([0-9a-f]{64})  (.+)$/.exec(l); return m ? [m[2], m[1]] : null; }).filter(Boolean));
  const changed = [], missing = [], have = new Set(files(root));
  for (const [f, h] of want) { if (!have.has(f)) missing.push(f); else if (sha(readFileSync(join(root, f))) !== h) changed.push(f); }
  const extra = [...have].filter((f) => !want.has(f));
  let sig = 'nesemnat';
  const sp = join(root, 'MANIFEST.sha256.sig');
  if (existsSync(sp) && pubPem) { try { sig = edVerify(null, Buffer.from(txt), createPublicKey(pubPem), Buffer.from(readFileSync(sp, 'utf8').trim(), 'base64')) ? 'valid' : 'INVALID'; } catch { sig = 'INVALID'; } }
  return { ok: !changed.length && !missing.length && sig !== 'INVALID', changed, missing, extra, signature: sig, files: want.size };
}
