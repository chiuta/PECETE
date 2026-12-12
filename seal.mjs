// SPDX-License-Identifier: Apache-2.0
// Criptare cu parolă (scrypt + AES-256-GCM) pentru chei și copii de rezervă. Fără dependențe.
import { scryptSync, randomBytes, createCipheriv, createDecipheriv } from 'node:crypto';
const P = { N: 2 ** 17, r: 8, p: 1, maxmem: 256 * 1024 * 1024 };
export function seal(buf, pass) {
  if (String(pass).length < 12) throw new Error('Parola trebuie să aibă cel puțin 12 caractere.');
  const salt = randomBytes(16), iv = randomBytes(12);
  const c = createCipheriv('aes-256-gcm', scryptSync(String(pass), salt, 32, P), iv);
  const ct = Buffer.concat([c.update(buf), c.final()]);
  return JSON.stringify({ v: 1, kdf: 'scrypt-17-8-1', salt: salt.toString('base64'), iv: iv.toString('base64'), tag: c.getAuthTag().toString('base64'), ct: ct.toString('base64') });
}
export function unseal(json, pass) {
  const f = JSON.parse(json);
  if (f.v !== 1) throw new Error('Format necunoscut.');
  try {
    const d = createDecipheriv('aes-256-gcm', scryptSync(String(pass), Buffer.from(f.salt, 'base64'), 32, P), Buffer.from(f.iv, 'base64'));
    d.setAuthTag(Buffer.from(f.tag, 'base64'));
    return Buffer.concat([d.update(Buffer.from(f.ct, 'base64')), d.final()]);
  } catch { throw new Error('Parolă greșită sau fișier alterat.'); }
}
