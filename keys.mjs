// SPDX-License-Identifier: Apache-2.0
// Chei separate pe aplicație, derivate dintr-o cheie principală (HKDF-SHA256), cu registru, rotație și revocare.
// O scurgere dintr-un depozit compromite doar acea aplicație; cheia principală nu pleacă din calculator.
import { hkdfSync, createPrivateKey, createPublicKey, createHash } from 'node:crypto';
import { readFileSync, writeFileSync, mkdirSync } from 'node:fs';
import { dirname } from 'node:path';
import { secure } from './secure.mjs';

const PKCS8 = Buffer.from('302e020100300506032b657004220420', 'hex');
export const keyIdOfPub = (pubPem) => createHash('sha256').update(createPublicKey(pubPem).export({ type: 'spki', format: 'der' })).digest('hex').slice(0, 16);

export function deriveRepoKey(masterPem, repo, epoch = 1) {
  const der = createPrivateKey(masterPem).export({ type: 'pkcs8', format: 'der' });
  const seed = der.subarray(der.length - 32);
  const okm = Buffer.from(hkdfSync('sha256', seed, Buffer.from('pecete-v1'), Buffer.from(`repo:${repo.toLowerCase()}:${epoch}`), 32));
  const priv = createPrivateKey({ key: Buffer.concat([PKCS8, okm]), format: 'der', type: 'pkcs8' });
  const privPem = priv.export({ type: 'pkcs8', format: 'pem' });
  const pubPem = createPublicKey(priv).export({ type: 'spki', format: 'pem' });
  return { privPem, pubPem, keyId: keyIdOfPub(pubPem), epoch };
}

export class Registry {
  constructor(path) { this.path = path; this.d = this._load(); }
  _load() { try { return JSON.parse(readFileSync(this.path, 'utf8')); } catch { return { repos: {} }; } }
  _save() { mkdirSync(dirname(this.path), { recursive: true }); writeFileSync(this.path, JSON.stringify(this.d, null, 1)); secure(this.path); }
  reload() { this.d = this._load(); }
  get(repo) { return this.d.repos[repo.toLowerCase()]; }
  /** Asigură o cheie pentru depozit și o înregistrează. */
  ensure(masterPem, repo) {
    const k = repo.toLowerCase(); const cur = this.d.repos[k] || { epoch: 1, revoked: [] };
    const dk = deriveRepoKey(masterPem, repo, cur.epoch);
    this.d.repos[k] = { ...cur, keyId: dk.keyId, createdAt: cur.createdAt || new Date().toISOString(), pub: dk.pubPem };
    this._save(); return dk;
  }
  /** Rotește: cheia veche este revocată, apare una nouă (epoca +1). */
  rotate(masterPem, repo, reason = 'rotație') {
    const k = repo.toLowerCase(); const cur = this.d.repos[k]; if (!cur) throw new Error('Depozit fără cheie.');
    (cur.revoked ||= []).push({ keyId: cur.keyId, epoch: cur.epoch, at: new Date().toISOString(), reason });
    cur.epoch++; const dk = deriveRepoKey(masterPem, repo, cur.epoch);
    cur.keyId = dk.keyId; cur.pub = dk.pubPem; cur.createdAt = new Date().toISOString();
    this._save(); return dk;
  }
  revokedList() { return Object.entries(this.d.repos).flatMap(([repo, v]) => (v.revoked || []).map((r) => ({ repo, ...r }))); }
}
