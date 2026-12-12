// SPDX-License-Identifier: Apache-2.0
// Estimare euristică a șansei de acceptare, pe aplicație și magazin. NU e o probabilitate măsurată:
// pornește de la tipul aplicației, scade pentru probleme din audit și pentru asemănarea cu alte aplicații.
// Scorul 0–100 ordonează coada; nu garantează nimic.

/** Șansa de bază după tip și magazin (0–100). Valori alese de PECETE pe baza regulilor magazinelor. */
const BASE = {
  rust:      { winget: 85, msstore: 70, snap: 80, flathub: 65, itch: 90, play: 0, appstore: 0 },
  android:   { play: 60, fdroid: 55, izzy: 80, galaxy: 60, huawei: 60 },
  ios:       { appstore: 50, altstore: 85 },
  extension: { extensions: 75 },
  html:      { itch: 90, msstore: 35, play: 22, appstore: 12 }, // site reambalat: risc mare pe magazinele mari
  node:      { snap: 60, winget: 60, itch: 70 },
  other:     { itch: 70 },
};
const PEN = { blocant: 30, avertisment: 6, sugestie: 1 };

/** audit: rezultatul audit(). extra: {native, hasPrivacy, tests}. Returnează {score, reasons[]}. */
export function scoreApp(kind, store, audit = null, extra = {}) {
  const base = BASE[kind]?.[store];
  if (base == null || base === 0) return { score: 0, reasons: ['Combinația tip/magazin nu e recomandată.'] };
  let s = base; const reasons = [`Pornire ${base} (${kind} pe ${store}).`];
  if (kind === 'html' && extra.native) { s += 30; reasons.push('+30 funcții native confirmate (nu e doar un site reambalat).'); }
  if (audit) {
    let cap = 0;
    for (const f of audit.findings || []) {
      if (f.stores?.length && !f.stores.includes(store)) continue;
      const p = PEN[f.sev] || 0; if (!p) continue;
      s -= p; if (f.sev === 'blocant') cap++;
      if (p >= 6) reasons.push(`-${p} ${f.sev}: ${f.msg}`);
    }
    if (cap) s = Math.min(s, 40); // cu o problemă blocantă, nu are sens să fie în față
  } else { s -= 8; reasons.push('-8 fără audit rulat încă.'); }
  if (extra.sim != null && extra.sim >= 0.4) { // asemănare cu alte aplicații proprii (risc 4.3a / „conținut similar")
    const big = ['play', 'appstore', 'msstore', 'galaxy', 'huawei'].includes(store), d = (extra.sim >= 0.8 ? 35 : extra.sim >= 0.6 ? 20 : 10) * (big ? 1 : 0.5);
    s -= d; reasons.push(`-${d} asemănare ${Math.round(extra.sim * 100)}% cu ${extra.simWith || 'altă aplicație'}.`);
  }
  if (extra.common != null && extra.common >= 0.5 && ['play', 'appstore', 'msstore'].includes(store)) { s -= 8; reasons.push('-8 mare parte din cod este șablon comun cu alte aplicații.'); }
  return { score: Math.max(0, Math.min(100, Math.round(s))), reasons };
}

/** apps: [{repo,kind,group,native,audit}]. Returnează clasamentul pe magazin, cu penalizare de asemănare. */
export function rank(apps, store) {
  const rows = apps.map((a) => ({ repo: a.repo, kind: a.kind, group: a.group || a.kind, ...scoreApp(a.kind, store, a.audit, a) })).filter((r) => r.score > 0);
  rows.sort((a, b) => b.score - a.score || a.repo.localeCompare(b.repo));
  const seen = {};
  for (const r of rows) { // al 4-lea și următoarele din același grup sunt mai riscante (conținut asemănător)
    const n = (seen[r.group] = (seen[r.group] || 0) + 1);
    if (n > 3) { const d = Math.min(20, (n - 3) * 2); r.score -= d; r.reasons.push(`-${d} asemănare cu alte ${n - 1} aplicații de același fel.`); }
  }
  return rows.sort((a, b) => b.score - a.score || a.repo.localeCompare(b.repo));
}
export function rankAll(apps, stores) { return Object.fromEntries(stores.map((st) => [st, rank(apps, st)])); }
