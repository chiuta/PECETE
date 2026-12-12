// SPDX-License-Identifier: Apache-2.0
// Verificare euristică a textelor de listare: formulări care duc frecvent la respingere.
// Nu înlocuiește regulile oficiale ale magazinelor; semnalează, nu garantează.
const R = (id, sev, re, why, suggest, stores) => ({ id, sev, re, why, suggest, stores });
export const RULES = [
  R('medical', 'blocant', /\b(vindec\w*|trateaz\w*|tratament\w*|cur[ăa] (boli|boala)|diagnostic\w*|elimin[ăa] (durerea|boala)|\bcures?\b|\bheals?\b|\btreats?\b|\bdiagnos\w+|\bcure[sd]?\b)/i,
    'Afirmații medicale (vindecare, tratament, diagnostic) cer dovezi și, adesea, statut de dispozitiv medical. Google și Apple le resping frecvent.',
    'Scrie „informații educative despre …; nu înlocuiește sfatul medicului”.', ['play', 'appstore', 'msstore', 'galaxy', 'huawei']),
  R('guarantee', 'important', /\b(garant\w*|100 ?%|sigur (func[țt]ioneaz[ăa]|rezultate)|guarantee[sd]?|risk[- ]free|fără riscuri)\b/i,
    'Garanții și procente absolute sunt considerate înșelătoare.', 'Descrie ce face aplicația, fără promisiuni de rezultat.'),
  R('prediction', 'important', /\b(prezice\w*|prevede\w* viitorul|îți (spune|arat[ăa]) viitorul|predict\w* (your )?future|fortune|ghicit\w*)\b/i,
    'Aplicațiile de ghicit/prezis sunt acceptate de obicei doar ca divertisment, cu mențiune clară.', 'Adaugă: „Aplicație de divertisment și cultură generală; nu oferă predicții reale.”'),
  R('superlative', 'minor', /\b(cel mai bun\w*|nr\.? ?1|#1|number ?one|best (app|in)|№ ?1)\b/i,
    'Superlativele nedovedite și „#1” încalcă regulile de metadate (Apple 2.3, Google Metadata policy).', 'Înlocuiește cu o descriere factuală.'),
  R('store-names', 'important', /\b(google play|app ?store|apple|microsoft store|samsung|android|iphone|windows)\b/i,
    'Numele altor platforme în titlu/cuvinte-cheie sunt interzise ca „spam de metadate” sau sugerează afiliere. În descriere sunt tolerate doar pentru compatibilitate.', 'Scoate-le din titlu și din cuvinte-cheie.', ['title']),
  R('official', 'important', /\b(oficial\w*|official|aprobat de|endorsed by|autorizat de|guvern\w*|ministerul)\b/i,
    'Sugerarea unei afilieri oficiale poate fi luată drept uzurpare de identitate.', 'Scrie explicit că aplicația este independentă.'),
  R('price', 'minor', /\b(gratis|gratuit\w*|free|ofert[ăa]|reducere|sale|discount)\b/i,
    'Prețul și promoțiile nu au ce căuta în titlu sau descrierea scurtă (Google Play).', 'Mută informația în descrierea lungă, dacă e cazul.', ['title', 'short']),
  R('child', 'important', /\b(copii|copil\w*|kids|children|minori)\b/i,
    'Dacă te adresezi copiilor intri sub reguli speciale (COPPA, Familii la Google, Kids Category).', 'Declară corect publicul țintă; evită cuvântul dacă aplicația nu e pentru copii.'),
  R('finance', 'important', /\b(câștig\w+ bani|castig\w+ bani|profit garantat|investi\w+|crypto|criptomonede|trading|earn money)\b/i,
    'Conținutul financiar cere declarații și licențe în mai multe țări.', 'Adaugă mențiunea că nu este sfat financiar.'),
  R('trademark', 'blocant', /\b(wd-?40|lotus|pointofix|scantailor|moho|brilliant|screenrec|browsershots|ccleaner|xenu|libreoffice|photoshop|whatsapp|facebook|instagram|youtube|netflix|tiktok|ibm)\b/i,
    'Mărci ale altora în titlu sau descriere pot duce la respingere pentru încălcarea mărcilor.', 'Folosește numele tău propriu; poți menționa „alternativă la …” doar în descrierea lungă, dacă magazinul o permite.'),
];
const TOPIC = [
  { id: 'divinatie', re: /\b(chiroman\w*|palmistry|bobi|descânt\w*|radiestezi\w*|dowsing|astrolog\w*|horoscop\w*|tarot|divina\w*)\b/i, text: 'Aplicație de divertisment și cultură generală. Conținutul nu constituie sfat medical, financiar sau juridic și nu oferă predicții verificabile.', textEn: 'Entertainment and general-culture app. Content is not medical, financial or legal advice and offers no verifiable predictions.' },
  { id: 'sanatate', re: /\b(acupunctur\w*|acupresiun\w*|diet\w*|nutri[țt]i\w*|aliment\w*|sănătate|health|medic\w*|terapi\w*)\b/i, text: 'Informații cu caracter educativ. Nu înlocuiesc consultul unui medic sau al altui specialist.', textEn: 'Educational information only. It does not replace advice from a doctor or other professional.' },
  { id: 'energie', re: /\b(inforenergetic\w*|bioenerg\w*|aur[ăa]|reiki|cakr\w*)\b/i, text: 'Conținut cultural și de dezvoltare personală, fără pretenție de eficacitate medicală dovedită.', textEn: 'Cultural and personal-development content, with no claim of proven medical efficacy.' },
  { id: 'psiho', re: /\b(iq|eq|cq|test de personalitate|coeficient de inteligen\w*|quotient)\b/i, text: 'Rezultatele au caracter orientativ și de divertisment; nu reprezintă o evaluare psihologică profesională.', textEn: 'Results are indicative and for entertainment; they are not a professional psychological assessment.' },
];
const FIELDS = ['title', 'short', 'full'];
/** text: { title, short, full, extra? } sau un șir. Returnează constatările și disclaimerele recomandate. */
export function scanText(text) {
  const t = typeof text === 'string' ? { full: text } : text || {};
  const all = FIELDS.map((f) => t[f] || '').join('\n') + '\n' + (t.extra || '');
  const out = [];
  for (const r of RULES) for (const f of FIELDS) {
    const v = t[f] || ''; if (!v) continue;
    if (r.stores && r.stores.some((s) => FIELDS.includes(s)) && !r.stores.includes(f)) continue; // reguli doar pe câmp
    const m = r.re.exec(v); if (m) out.push({ id: r.id, sev: r.sev, field: f, match: m[0], why: r.why, suggest: r.suggest, stores: r.stores?.filter((s) => !FIELDS.includes(s)) || [] });
  }
  const words = (t.short || '').toLowerCase().match(/[a-zăâîșț]{4,}/g) || [], cnt = {};
  for (const w of words) cnt[w] = (cnt[w] || 0) + 1;
  const rep = Object.entries(cnt).find(([, n]) => n >= 3);
  if (rep) out.push({ id: 'stuffing', sev: 'important', field: 'short', match: rep[0], why: 'Cuvânt repetat de prea multe ori în descrierea scurtă: „keyword stuffing”.', suggest: 'Reformulează natural.', stores: [] });
  const caps = ((t.title || '').match(/[A-ZĂÂÎȘȚ]/g) || []).length, letters = ((t.title || '').match(/[A-Za-zĂÂÎȘȚăâîșț]/g) || []).length;
  if (letters >= 8 && caps / letters > 0.7) out.push({ id: 'allcaps', sev: 'minor', field: 'title', match: t.title, why: 'Titlu scris numai cu majuscule.', suggest: 'Folosește majuscule normale.', stores: [] });
  if (/[\u{1F300}-\u{1FAFF}☀-➿]/u.test(t.title || '')) out.push({ id: 'emoji', sev: 'minor', field: 'title', match: '(emoji)', why: 'Emoji în titlu sunt respinse de Google Play.', suggest: 'Scoate-le.', stores: ['play'] });
  const topics = TOPIC.filter((x) => x.re.test(all));
  const hasDisc = /(nu (înlocuie[sș]te|constituie|ofer[ăa])|not (a substitute|medical|financial)|divertisment|entertainment|educativ|educational)/i.test(all);
  const disclaimers = topics.map((x) => ({ topic: x.id, ro: x.text, en: x.textEn, present: hasDisc }));
  const missing = disclaimers.some((d) => !d.present);
  if (missing) out.push({ id: 'disclaimer', sev: 'important', field: 'full', match: topics.map((x) => x.id).join(', '), why: 'Subiect sensibil fără mențiune de tipul „divertisment / nu înlocuiește sfatul unui specialist”.', suggest: disclaimers.map((d) => d.ro).join(' '), stores: [] });
  const w = { blocant: 25, important: 10, minor: 3 };
  const score = Math.max(0, 100 - out.reduce((n, f) => n + (w[f.sev] || 0), 0));
  return { findings: out, topics: topics.map((x) => x.id), disclaimers, score };
}
