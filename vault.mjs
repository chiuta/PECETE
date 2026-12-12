// SPDX-License-Identifier: Apache-2.0
// Seif local PECETE: conturile magazinelor, criptate cu parola ta principală (scrypt + AES-256-GCM).
// Nimic nu pleacă de pe calculator. Fără dependențe.
import { secure } from './secure.mjs';
import { scryptSync, randomBytes, createCipheriv, createDecipheriv, createHmac, randomInt } from 'node:crypto';
import { readFileSync, writeFileSync, existsSync, mkdirSync, chmodSync, renameSync } from 'node:fs';
import { dirname } from 'node:path';

const SCRYPT = { N: 1 << 17, r: 8, p: 1, maxmem: 256 * 1024 * 1024 };
const deriveKey = (pass, salt) => scryptSync(pass.normalize('NFKC'), salt, 32, SCRYPT);

export function base32decode(s) {
  const A = 'ABCDEFGHIJKLMNOPQRSTUVWXYZ234567';
  s = String(s).toUpperCase().replace(/[\s=-]/g, '');
  let bits = '';
  for (const c of s) { const i = A.indexOf(c); if (i < 0) throw new Error('secret TOTP invalid (nu e base32)'); bits += i.toString(2).padStart(5, '0'); }
  const out = [];
  for (let i = 0; i + 8 <= bits.length; i += 8) out.push(parseInt(bits.slice(i, i + 8), 2));
  return Buffer.from(out);
}

/** RFC 6238, SHA-1, 30 s, 6 cifre (implicit) */
export function totp(secret, at = Date.now(), digits = 6, step = 30) {
  const key = base32decode(secret);
  const ctr = Buffer.alloc(8); ctr.writeBigUInt64BE(BigInt(Math.floor(at / 1000 / step)));
  const h = createHmac('sha1', key).update(ctr).digest();
  const o = h[h.length - 1] & 15;
  const n = ((h[o] & 0x7f) << 24) | (h[o + 1] << 16) | (h[o + 2] << 8) | h[o + 3];
  return String(n % 10 ** digits).padStart(digits, '0');
}
export const totpRemaining = (at = Date.now(), step = 30) => step - (Math.floor(at / 1000) % step);

export function generatePassword(len = 24) {
  const sets = ['abcdefghijkmnopqrstuvwxyz', 'ABCDEFGHJKLMNPQRSTUVWXYZ', '23456789', '!@#$%^&*-_=+?'];
  const all = sets.join('');
  const out = sets.map((s) => s[randomInt(s.length)]);
  while (out.length < len) out.push(all[randomInt(all.length)]);
  for (let i = out.length - 1; i > 0; i--) { const j = randomInt(i + 1); [out[i], out[j]] = [out[j], out[i]]; }
  return out.join('');
}

export class Vault {
  constructor(path, idleMs = 10 * 60 * 1000) { this.path = path; this.idleMs = idleMs; this.key = null; this.salt = null; this.data = null; this.timer = null; }
  exists() { return existsSync(this.path); }
  get unlocked() { return !!this.key; }
  touch() { clearTimeout(this.timer); if (this.key) { this.timer = setTimeout(() => this.lock(), this.idleMs); this.timer.unref?.(); } }
  lock() { clearTimeout(this.timer); this.key = null; this.data = null; }

  init(pass) {
    if (this.exists()) throw new Error('Seiful există deja.');
    if (String(pass).length < 12) throw new Error('Parola principală trebuie să aibă cel puțin 12 caractere.');
    this.salt = randomBytes(16); this.key = deriveKey(pass, this.salt); this.data = { entries: [] };
    this._save(); this.touch();
  }
  unlock(pass) {
    const f = JSON.parse(readFileSync(this.path, 'utf8'));
    const salt = Buffer.from(f.salt, 'base64'); const key = deriveKey(pass, salt);
    try {
      const d = createDecipheriv('aes-256-gcm', key, Buffer.from(f.iv, 'base64')); d.setAuthTag(Buffer.from(f.tag, 'base64'));
      this.data = JSON.parse(Buffer.concat([d.update(Buffer.from(f.ct, 'base64')), d.final()]).toString('utf8'));
    } catch { throw new Error('Parolă principală greșită.'); }
    this.salt = salt; this.key = key; this.touch();
  }
  _need() { if (!this.key) throw new Error('Seiful este blocat.'); this.touch(); }
  _save() {
    const iv = randomBytes(12); const c = createCipheriv('aes-256-gcm', this.key, iv);
    const ct = Buffer.concat([c.update(JSON.stringify(this.data), 'utf8'), c.final()]);
    const out = { v: 1, kdf: 'scrypt', N: SCRYPT.N, salt: this.salt.toString('base64'), iv: iv.toString('base64'), tag: c.getAuthTag().toString('base64'), ct: ct.toString('base64') };
    mkdirSync(dirname(this.path), { recursive: true });
    const tmp = this.path + '.tmp'; writeFileSync(tmp, JSON.stringify(out)); secure(tmp);
    renameSync(tmp, this.path);
  }
  list() { this._need(); return this.data.entries.map(({ password, totp: t, notes, ...rest }) => ({ ...rest, hasPassword: !!password, hasTotp: !!t, hasNotes: !!notes })); }
  get(id, field) {
    this._need(); const e = this.data.entries.find((x) => x.id === id); if (!e) throw new Error('Intrare inexistentă.');
    if (!['password', 'username', 'notes'].includes(field)) throw new Error('Câmp invalid.');
    return e[field] || '';
  }
  code(id) {
    this._need(); const e = this.data.entries.find((x) => x.id === id); if (!e?.totp) throw new Error('Intrarea nu are secret TOTP.');
    return { code: totp(e.totp), remaining: totpRemaining() };
  }
  put(entry) {
    this._need();
    const clip = (v, n) => String(v ?? '').slice(0, n);
    if (entry.totp) base32decode(entry.totp);
    const id = entry.id || randomBytes(8).toString('hex');
    const cur = this.data.entries.find((x) => x.id === id);
    const next = { id, store: clip(entry.store, 60), name: clip(entry.name, 120), url: clip(entry.url, 300), username: clip(entry.username, 200),
      password: entry.password !== undefined && entry.password !== '' ? clip(entry.password, 500) : (cur?.password || ''),
      totp: entry.totp !== undefined && entry.totp !== '' ? clip(entry.totp, 200).replace(/\s/g, '') : (cur?.totp || ''),
      notes: entry.notes !== undefined ? clip(entry.notes, 4000) : (cur?.notes || ''), updated: new Date().toISOString() };
    if (cur) Object.assign(cur, next); else this.data.entries.push(next);
    this._save(); return id;
  }
  remove(id) { this._need(); this.data.entries = this.data.entries.filter((x) => x.id !== id); this._save(); }
  changePassphrase(oldPass, newPass) {
    this._need(); if (String(newPass).length < 12) throw new Error('Parola nouă trebuie să aibă cel puțin 12 caractere.');
    const f = JSON.parse(readFileSync(this.path, 'utf8')); deriveKey(oldPass, Buffer.from(f.salt, 'base64'));
    const probe = new Vault(this.path); probe.unlock(oldPass); probe.lock();
    this.salt = randomBytes(16); this.key = deriveKey(newPass, this.salt); this._save();
  }
}
