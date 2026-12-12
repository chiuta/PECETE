// SPDX-License-Identifier: Apache-2.0
// Tablou de respingeri, calibrarea scorurilor și alegerea aplicațiilor-pilot.
const CAT = [
  ['confidențialitate', /privacy|confiden|data safety|5\.1|politic/i], ['metadate', /metadata|metadate|descri|screenshot|captur|2\.3|keyword|titl/i],
  ['funcționalitate minimă / duplicat', /4\.3|4\.2|spam|minimum functionality|duplicat|similar|template|șablon|repackag/i], ['stabilitate', /crash|bug|nu pornește|2\.1|blochează|freeze/i],
  ['plăți', /payment|plăț|3\.1|billing|in-app/i], ['conținut', /content|conținut|medical|health|sănătate|1\.[0-9]|abusive|ofensator/i], ['semnare / pachet', /sign|semn|certific|package|manifest|10\.1|target ?sdk/i],
];
export const categorize = (note) => CAT.find(([, re]) => re.test(note || ''))?.[0] || 'altele';
export function rejections(items) {
  const rej = Object.values(items).filter((i) => i.status === 'rejected'), byStore = {}, byCat = {};
  for (const i of rej) { const cat = categorize(i.note); (byStore[i.store] ||= []).push({ repo: i.repo, note: i.note || '', cat, at: i.decidedAt }); (byCat[cat] ||= new Set()).add(i.repo); }
  const repeated = Object.entries(byCat).filter(([, s]) => s.size >= 2).map(([cat, s]) => ({ cat, apps: [...s], hint: `Aceeași categorie („${cat}”) la ${s.size} aplicații: repară cauza în toate înainte de următorul val.` }));
  const decided = Object.values(items).filter((i) => ['live', 'rejected'].includes(i.status));
  return { total: rej.length, decided: decided.length, rate: decided.length ? rej.length / decided.length : null, byStore, categories: Object.fromEntries(Object.entries(byCat).map(([k, s]) => [k, s.size])), repeated };
}
/** Compară scorul prezis cu rezultatul real. Cu puține date, spune asta, nu inventează. */
export function calibration(items) {
  const done = Object.values(items).filter((i) => ['live', 'rejected'].includes(i.status) && typeof i.score === 'number');
  const B = [[0, 39], [40, 59], [60, 79], [80, 100]].map(([lo, hi]) => { const m = done.filter((i) => i.score >= lo && i.score <= hi), ok = m.filter((i) => i.status === 'live').length; return { range: `${lo}-${hi}`, n: m.length, accepted: ok, rate: m.length ? ok / m.length : null }; });
  const enough = done.length >= 10; let note = enough ? '' : `Doar ${done.length} decizii cu scor: prea puține pentru concluzii (minimum 10).`;
  if (enough) { const hi = B[3], lo = B[0]; if (hi.n >= 3 && lo.n >= 3 && hi.rate != null && lo.rate != null && hi.rate <= lo.rate) note = 'Scorurile mari nu prezic mai bine decât cele mici: euristica trebuie revăzută.'; else note = 'Tendință rezonabilă; continuă să colectezi rezultate.'; }
  return { n: done.length, buckets: B, enough, note };
}
/** Alege până la 3 aplicații de tipuri diferite, cu scor bun și asemănare mică, pentru primul val de probă. */
export function pilot(apps) {
  const seen = new Set(), out = [];
  for (const a of [...apps].filter((x) => x.ready !== false).sort((a, b) => (b.score ?? 0) - (a.score ?? 0) || (a.sim ?? 0) - (b.sim ?? 0))) {
    if (seen.has(a.kind) || (a.sim ?? 0) >= 0.6) continue; seen.add(a.kind); out.push({ repo: a.repo, kind: a.kind, score: a.score ?? null, why: `tip ${a.kind}, scor ${a.score ?? '?'}${a.sim != null ? `, asemănare ${Math.round(a.sim * 100)}%` : ''}` }); if (out.length === 3) break;
  }
  return out;
}
