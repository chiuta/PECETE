// SPDX-License-Identifier: Apache-2.0
// Asistent de completare: listă ordonată de pași pentru fiecare magazin, cu valorile gata de copiat.
// Nu creează conturi și nu completează formulare în locul tău: tu lipești, tu apeși.
export const CONSOLE = {
  play: { name: 'Google Play Console', url: 'https://play.google.com/console' },
  appstore: { name: 'App Store Connect', url: 'https://appstoreconnect.apple.com' },
  msstore: { name: 'Microsoft Partner Center', url: 'https://partner.microsoft.com/dashboard' },
  huawei: { name: 'Huawei AppGallery Connect', url: 'https://developer.huawei.com/consumer/en/console' },
  galaxy: { name: 'Samsung Seller Office', url: 'https://seller.samsungapps.com' },
  amazon: { name: 'Amazon Developer Console', url: 'https://developer.amazon.com/apps-and-games' },
  snap: { name: 'Snapcraft dashboard', url: 'https://snapcraft.io/snaps' },
  extensions: { name: 'Firefox Add-on Developer Hub', url: 'https://addons.mozilla.org/developers/' },
};
const upload = { play: 'Încarcă fișierul .aab semnat (nu .apk) în pista de testare, apoi în producție.', appstore: 'Încarcă build-ul din TestFlight și atașează-l la versiune.', msstore: 'Încarcă pachetul .msix sau .msixbundle semnat.', huawei: 'Încarcă .apk sau .aab.', galaxy: 'Încarcă .apk sau .aab.', amazon: 'Încarcă .apk.', snap: 'Publică cu snapcraft; canalul „stable” după testare.', extensions: 'Încarcă .zip-ul extensiei.' };
const ratings = { play: 'Completează chestionarul IARC (Clasificarea conținutului).', appstore: 'Completează chestionarul de vârstă (Age Rating).', msstore: 'Completează chestionarul IARC.', huawei: 'Completează clasificarea de vârstă.', galaxy: 'Completează clasificarea de vârstă.', amazon: 'Completează clasificarea de conținut.' };
/** in: { repo, store, listing:{title,short,full}, privacyUrl, shots:[paths], icon, translationsDir, answers:[[q,a]], progress:{} } */
export function checklist(o) {
  const c = CONSOLE[o.store] || { name: o.store, url: '' }, L = o.listing || {}, P = o.progress || {}, steps = [];
  const add = (id, title, kind, extra = {}) => steps.push({ id, title, kind, done: !!P[id], ...extra });
  add('open', `Deschide ${c.name} și alege aplicația`, 'link', { url: c.url, note: 'Contul îl creezi și îl confirmi tu (verificare, 2FA, plăți). PECETE nu face asta.' });
  if (L.title) add('title', 'Numele aplicației', 'copy', { value: L.title });
  if (L.short) add('short', 'Descrierea scurtă', 'copy', { value: L.short });
  if (L.full) add('full', 'Descrierea completă', 'copy', { value: L.full });
  if (!L.title || !L.full) add('text-missing', 'Scrie descrierea (README-ul nu are suficient text)', 'check', { note: 'PECETE nu inventează texte.' });
  add('privacy', 'Adresa politicii de confidențialitate', o.privacyUrl ? 'copy' : 'check', o.privacyUrl ? { value: o.privacyUrl } : { note: 'Generează și publică politica (pasul 9), apoi revino.' });
  if (o.icon) add('icon', 'Pictograma', 'file', { path: o.icon });
  if ((o.shots || []).length) add('shots', `Capturile de ecran (${o.shots.length})`, 'file', { paths: o.shots });
  else add('shots-missing', 'Generează capturile de ecran (pasul 9)', 'check');
  if (o.translationsDir) add('translations', 'Traducerile (după revizuire)', 'file', { path: o.translationsDir });
  for (const [i, [q, a]] of (o.answers || []).entries()) add('ans' + i, q, 'copy', { value: a, note: 'Răspuns sugerat de audit. Confirmă-l tu.' });
  if (ratings[o.store]) add('rating', ratings[o.store], 'check');
  if (upload[o.store]) add('upload', upload[o.store], 'check');
  add('submit', 'Trimite la verificare, apoi notează în planul PECETE (pasul 8) rezultatul', 'check');
  const done = steps.filter((s) => s.done).length;
  return { repo: o.repo, store: o.store, console: c, steps, done, total: steps.length };
}
