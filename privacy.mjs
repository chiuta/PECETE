// SPDX-License-Identifier: Apache-2.0
// Politică de confidențialitate generată din faptele găsite de audit. Nu inventează: ce nu se știe rămâne marcat „[de completat]”.
const esc = (s) => String(s ?? '').replace(/[&<>"]/g, (c) => ({ '&': '&amp;', '<': '&lt;', '>': '&gt;', '"': '&quot;' }[c]));
const T = {
  ro: { h: 'Politica de confidențialitate', upd: 'Ultima actualizare', who: 'Cine este responsabil', whoP: (d, c) => `Aplicația este publicată de ${d}. Contact: ${c}.`, coll: 'Ce date colectăm',
    none: 'Auditul automat nu a detectat colectare sau trimitere de date. [de completat: confirmă că aplicația nu trimite date personale]', net: 'Aplicația face cereri de rețea. Datele trimise sunt cele strict necesare funcției cerute de tine. Verifică și completează mai jos ce anume se trimite.',
    trk: 'Au fost detectate componente de urmărire sau analiză. Descrie aici exact ce date colectează, scopul și baza legală.', perm: 'Permisiuni folosite', permNone: 'Aplicația nu cere permisiuni speciale.', third: 'Servicii și servere externe', thirdNone: '[de completat: confirmă că aplicația nu contactează servere ale unor terți]', thirdP: 'Aplicația poate contacta:',
    keep: 'Cât timp păstrăm datele', keepP: 'Datele locale rămân pe dispozitiv până le ștergi sau dezinstalezi aplicația. Nu păstrăm copii pe servere proprii.', kids: 'Copii', kidsP: 'Aplicația nu se adresează în mod special copiilor sub 13 ani și nu colectează cu bună știință date de la ei.',
    rights: 'Drepturile tale', rightsP: 'Conform Regulamentului (UE) 2016/679 (GDPR) ai dreptul de acces, rectificare, ștergere, restricționare, portabilitate și opoziție, precum și dreptul de a depune plângere la autoritatea de protecție a datelor. Ne poți scrie la adresa de contact.', chg: 'Modificări', chgP: 'Dacă politica se schimbă, publicăm versiunea nouă la această adresă, cu data actualizării.', todo: '[de completat]' },
  en: { h: 'Privacy Policy', upd: 'Last updated', who: 'Who is responsible', whoP: (d, c) => `The app is published by ${d}. Contact: ${c}.`, coll: 'What data we collect',
    none: 'The automated audit detected no data collection or transmission. [to be completed: confirm that the app sends no personal data]', net: 'The app makes network requests. Data sent is limited to what the feature you use needs. Review and complete below what exactly is sent.',
    trk: 'Tracking or analytics components were detected. Describe here exactly which data they collect, why, and on what legal basis.', perm: 'Permissions used', permNone: 'The app requests no special permissions.', third: 'External services and servers', thirdNone: '[to be completed: confirm that the app contacts no third-party servers]', thirdP: 'The app may contact:',
    keep: 'How long we keep data', keepP: 'Local data stays on your device until you delete it or uninstall the app. We keep no copies on our own servers.', kids: 'Children', kidsP: 'The app is not directed at children under 13 and does not knowingly collect their data.',
    rights: 'Your rights', rightsP: 'Under Regulation (EU) 2016/679 (GDPR) you have the right to access, rectify, erase, restrict, port and object to the processing of your data, and to lodge a complaint with a data-protection authority. Write to us at the contact address.', chg: 'Changes', chgP: 'If this policy changes, we publish the new version at this address with its update date.', todo: '[to be completed]' },
};
export function policy({ name, facts = {}, developer, contact, lang = 'ro', date = new Date().toISOString().slice(0, 10) }) {
  const t = T[lang] || T.ro, w = [];
  if (!contact) w.push(lang === 'ro' ? 'Nu ai dat un contact: politica are câmp de completat. Magazinele cer un contact real.' : 'No contact given: the policy has a field to complete.');
  if (!developer) w.push(lang === 'ro' ? 'Nu ai dat numele dezvoltatorului.' : 'Developer name missing.');
  if (facts.trackers) w.push(lang === 'ro' ? 'Auditul a găsit urmăritoare: secțiunea de date trebuie completată de tine.' : 'Trackers were found: complete the data section yourself.');
  if (facts.network && !facts.trackers) w.push(lang === 'ro' ? 'Aplicația folosește rețeaua: descrie ce se trimite.' : 'The app uses the network: describe what is sent.');
  const P = facts.permissions || [], H = (facts.externalHosts || []).slice(0, 20);
  const body = [
    `<h2>${t.who}</h2><p>${esc(t.whoP(developer || t.todo, contact || t.todo))}</p>`,
    `<h2>${t.coll}</h2><p>${esc(facts.trackers ? t.trk : facts.network ? t.net : t.none)}</p>${facts.network || facts.trackers ? `<p>${esc(t.todo)}</p>` : ''}`,
    `<h2>${t.perm}</h2>${P.length ? `<ul>${P.map((p) => `<li>${esc(p)}</li>`).join('')}</ul>` : `<p>${t.permNone}</p>`}`,
    `<h2>${t.third}</h2>${H.length ? `<p>${t.thirdP}</p><ul>${H.map((h) => `<li>${esc(h)}</li>`).join('')}</ul>` : `<p>${t.thirdNone}</p>`}`,
    `<h2>${t.keep}</h2><p>${t.keepP}</p>`, `<h2>${t.kids}</h2><p>${t.kidsP}</p>`, `<h2>${t.rights}</h2><p>${t.rightsP}</p>`, `<h2>${t.chg}</h2><p>${t.chgP}</p>`,
  ].join('\n');
  const html = `<!doctype html>\n<html lang="${lang}"><head><meta charset="utf-8"><meta name="viewport" content="width=device-width,initial-scale=1"><title>${esc(name)} · ${t.h}</title><style>body{font:17px/1.6 system-ui,sans-serif;max-width:46rem;margin:2rem auto;padding:0 1rem;color:#1b1b1b;background:#fff}h1{font-size:1.7rem}h2{font-size:1.15rem;margin-top:1.6rem}a{color:#0b4f9c}</style></head><body><main><h1>${esc(name)}: ${t.h}</h1><p>${t.upd}: ${esc(date)}</p>\n${body}\n</main></body></html>\n`;
  return { html, warnings: w, complete: !/\[(de completat|to be completed)\]/.test(html) };
}
