// SPDX-License-Identifier: Apache-2.0
// Memento: termene de expirare și sarcini periodice (chei, certificate, teste de restaurare).
import { readFileSync, writeFileSync, mkdirSync } from 'node:fs';
import { dirname } from 'node:path';
import { randomBytes } from 'node:crypto';
export const SUGGESTED = [
  { title: 'Cheia API App Store Connect', repeatDays: 365, note: 'Cheile API nu expiră singure, dar rotește-le anual și revocă-le pe cele vechi.' },
  { title: 'Certificat de distribuție Apple', repeatDays: 365, note: 'Certificatele Apple expiră după un an. Fără el nu poți trimite versiuni noi.' },
  { title: 'Abonamentul Apple Developer', repeatDays: 365, note: 'Dacă expiră, aplicațiile sunt scoase din magazin.' },
  { title: 'Cheia contului de serviciu Google Play', repeatDays: 365, note: 'Rotește cheia JSON anual și actualizează secretul din GitHub.' },
  { title: 'Secretul aplicației Azure AD (Microsoft Store)', repeatDays: 365, note: 'Secretele Azure au termen de cel mult 24 de luni; verifică data reală în portal.' },
  { title: 'Rotirea cheii de semnare PECETE', repeatDays: 365, note: 'Pasul 10, secțiunea chei: rotește cheia pe aplicație.' },
  { title: 'Test de restaurare a copiei de rezervă', repeatDays: 90, note: 'Restaurează copia pe un folder gol (previzualizare) ca să știi că parola și fișierul merg.' },
  { title: 'Reînnoire domeniu (chiuta.ro, trom.tf, peertube.ro etc.)', repeatDays: 365, note: 'Politica de confidențialitate și paginile de descărcare depind de domeniu.' },
  { title: 'Verificare manuală a regulilor magazinelor', repeatDays: 90, note: 'Limitele din PECETE sunt euristici; regulile reale se schimbă.' },
];
const dayNum = (s) => Math.floor(Date.parse(s + 'T00:00:00Z') / 86400000);
export const addDaysISO = (s, n) => new Date((dayNum(s) + n) * 86400000).toISOString().slice(0, 10);
export class Memento {
  constructor(path) { this.path = path; this.d = { items: [] }; try { this.d = JSON.parse(readFileSync(path, 'utf8')); } catch {} this.d.items ||= []; }
  save() { mkdirSync(dirname(this.path), { recursive: true }); writeFileSync(this.path, JSON.stringify(this.d, null, 1)); }
  add({ title, due, repeatDays = 0, note = '' }) {
    if (!/^\d{4}-\d{2}-\d{2}$/.test(due || '') || isNaN(dayNum(due))) throw new Error('Data trebuie să fie AAAA-LL-ZZ');
    title = String(title || '').trim().slice(0, 120); if (!title) throw new Error('Lipsește titlul');
    repeatDays = Math.max(0, Math.min(3650, Math.floor(+repeatDays || 0)));
    const it = { id: randomBytes(4).toString('hex'), title, due, repeatDays, note: String(note).slice(0, 300) }; this.d.items.push(it); this.save(); return it;
  }
  remove(id) { this.d.items = this.d.items.filter((i) => i.id !== id); this.save(); }
  done(id, today) { const it = this.d.items.find((i) => i.id === id); if (!it) throw new Error('Nu există'); if (it.repeatDays) { it.due = addDaysISO(today > it.due ? today : it.due, it.repeatDays); it.lastDone = today; } else this.d.items = this.d.items.filter((i) => i.id !== id); this.save(); return it; }
  status(today, lead = 30) { return this.d.items.map((i) => { const left = dayNum(i.due) - dayNum(today); return { ...i, left, state: left < 0 ? 'expirat' : left <= lead ? 'curând' : 'ok' }; }).sort((a, b) => a.left - b.left); }
}
