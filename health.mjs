// SPDX-License-Identifier: Apache-2.0
// Verificare de sănătate: integritatea kitului, termene, vârsta copiei de rezervă, cheia necriptată.
import { existsSync, readFileSync, writeFileSync } from 'node:fs';
import { join } from 'node:path';
import { selfCheck } from './selfcheck.mjs';
import { Memento } from './memento.mjs';
export const todayISO = (tz) => { try { return new Intl.DateTimeFormat('en-CA', { timeZone: tz, year: 'numeric', month: '2-digit', day: '2-digit' }).format(new Date()); } catch { return new Date().toISOString().slice(0, 10); } };
export function markBackup(home, now = Date.now()) { try { writeFileSync(join(home, 'backup-at.json'), JSON.stringify({ at: new Date(now).toISOString() })); } catch {} }
export function runHealth({ home, root, tz, now = Date.now(), backupMaxDays = 30 }) {
  const problems = [];
  try { let pub = null; try { pub = readFileSync(join(home, 'pecete.pub'), 'utf8'); } catch {} const r = selfCheck(root, pub); if (r.error) problems.push({ id: 'selfcheck', sev: 'avertisment', msg: 'Verificarea kitului: ' + r.error }); else if (!r.ok) problems.push({ id: 'selfcheck', sev: 'grav', msg: `Fișiere ale kitului s-au schimbat: ${r.changed.length} modificate, ${r.missing.length} lipsă (${r.changed.concat(r.missing).slice(0, 3).join(', ')}).` }); } catch (e) { problems.push({ id: 'selfcheck', sev: 'avertisment', msg: 'Nu am putut verifica kitul: ' + e.message }); }
  const m = new Memento(join(home, 'memento.json'));
  for (const i of m.status(todayISO(tz))) if (i.state === 'expirat') problems.push({ id: 'memento:' + i.id, sev: 'grav', msg: `Termen depășit de ${-i.left} zile: ${i.title}` }); else if (i.state === 'curând') problems.push({ id: 'memento:' + i.id, sev: 'avertisment', msg: `Peste ${i.left} zile: ${i.title}` });
  if (existsSync(join(home, 'pecete.key')) && !existsSync(join(home, 'pecete.key.enc'))) problems.push({ id: 'key-plain', sev: 'avertisment', msg: 'Cheia de semnare este necriptată pe disc (pasul 10).' });
  let bk = null; try { bk = Date.parse(JSON.parse(readFileSync(join(home, 'backup-at.json'), 'utf8')).at); } catch {}
  if (existsSync(join(home, 'pecete.pub'))) { if (!bk) problems.push({ id: 'backup', sev: 'avertisment', msg: 'Nu ai făcut nicio copie de rezervă (pasul 10).' }); else if ((now - bk) / 86400000 > backupMaxDays) problems.push({ id: 'backup', sev: 'avertisment', msg: `Ultima copie de rezervă e veche de ${Math.floor((now - bk) / 86400000)} zile.` }); }
  return { ok: !problems.some((p) => p.sev === 'grav'), clean: !problems.length, problems, at: new Date(now).toISOString() };
}
