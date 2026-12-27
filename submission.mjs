// SPDX-License-Identifier: Apache-2.0
// Kit de trimitere pe aplicație și magazin: texte din README-ul tău (cu limite de caractere), răspunsuri sugerate
// la formularele de confidențialitate (din ce găsește auditul) și o listă de verificat. Nu inventează conținut.
const LIM = {
  play: { name: 30, short: 80, full: 4000 },
  appstore: { name: 30, subtitle: 30, promo: 170, full: 4000, keywords: 100 },
  msstore: { name: 100, short: 100, full: 10000 },
  generic: { name: 50, short: 120, full: 4000 },
};
const clip = (s, n) => (s.length <= n ? s : s.slice(0, n - 1).replace(/\s+\S*$/, '') + '…');
const para = (md) => md.split(/\n\s*\n/).map((p) => p.replace(/^#+\s.*$/gm, '').replace(/[*_`>]/g, '').replace(/\[([^\]]+)\]\([^)]+\)/g, '$1').replace(/\s+/g, ' ').trim()).filter((p) => p.length > 30 && !/^https?:\/\//.test(p));
const titleOf = (md, fallback) => (/^#\s+(.+)$/m.exec(md)?.[1] || fallback).replace(/[*_`]/g, '').trim();

export function dataSafety(facts, kind) {
  const P = facts.permissions || [], uses = (re) => P.some((p) => re.test(p));
  const rows = [
    ['Colectează date personale', facts.trackers ? 'DA (urmărire/analitice detectate): declară tipurile exacte' : (facts.network ? 'Verifică: aplicația face cereri de rețea; declară ce trimite' : '[de completat: confirmă că aplicația nu trimite date] (auditul nu a detectat rețea sau urmăritoare)')],
    ['Partajează date cu terți', facts.trackers ? 'DA, probabil (urmăritoare)' : (facts.externalHosts?.length ? `Verifică serverele contactate: ${facts.externalHosts.slice(0, 6).join(', ')}` : '[de completat: confirmă] (auditul nu a detectat servere externe)')],
    ['Locație', uses(/LOCATION/) ? 'Permisiune de locație prezentă: declară' : 'Nicio permisiune de locație'],
    ['Fotografii / fișiere', uses(/STORAGE|MEDIA|CAMERA/) ? 'Acces la stocare sau cameră: declară' : 'Nicio permisiune de stocare sau cameră'],
    ['Microfon', uses(/RECORD_AUDIO/) ? 'Permisiune de microfon prezentă: declară' : 'Nicio permisiune de microfon'],
    ['Contacte, SMS, apeluri', uses(/CONTACTS|SMS|CALL_LOG|PHONE/) ? 'Permisiuni sensibile prezente: justificare obligatorie' : 'Niciuna'],
    ['Datele sunt criptate în tranzit', facts.network ? 'Verifică: folosești doar HTTPS' : '[de completat: confirmă că nu există trafic]'],
    ['Utilizatorul poate cere ștergerea datelor', facts.network ? 'Trebuie să existe o cale (e-mail sau în aplicație)' : '[de completat: confirmă că datele rămân doar local]'],
  ];
  return rows;
}

/** Câmpurile brute ale listării (nume, descriere scurtă și lungă), reutilizate la traduceri. */
export function listingOf({ name, facts = {} }) {
  const md = facts.readme || '', ps = para(md), title = titleOf(md, name);
  const short = ps[0] || `${name}: aplicație gratuită, fără cont și fără urmărire.`;
  return { title, short, full: ps.slice(0, 6).join('\n\n') || short, hasText: ps.length > 0 };
}
export { LIM };

export function buildKit({ name, kind = [], facts = {}, findings = [], profile = {}, repoUrl = '' }) {
  const md = facts.readme || ''; const ps = para(md), title = titleOf(md, name);
  const short = ps[0] || `${name}: aplicație gratuită, fără cont și fără urmărire.`;
  const full = ps.slice(0, 6).join('\n\n') || short;
  const warns = [];
  if (!ps.length) warns.push('README-ul nu are paragrafe descriptive: textele de mai jos sunt generice. Scrie descrieri proprii, diferite pentru fiecare aplicație.');
  const files = {}; const ds = dataSafety(facts, kind);
  const dsTxt = ds.map(([a, b]) => `- **${a}:** ${b}`).join('\n');
  const field = (label, val, max) => `### ${label}${max ? ` (maxim ${max} caractere; acum ${val.length})` : ''}\n\n${val}\n${max && val.length > max ? `\n> Depășește limita cu ${val.length - max} caractere; textul propus este tăiat în versiunea de sus.\n` : ''}`;
  const priv = profile.privacyUrl || '(adresa politicii de confidențialitate; obligatorie)';
  const sup = profile.email || profile.supportEmail || '(e-mail de contact)';
  const trader = `- **Declarație de comerciant (UE):** Apple și Google Play cer să declari dacă acționezi ca „trader" și, dacă da, adresa și datele de contact. Verifică cerința curentă în consola fiecărui magazin.`;
  const common = (L) => [
    field('Nume', clip(title, L.name), L.name), field('Descriere scurtă', clip(short, L.short || 80), L.short || 80), field('Descriere completă', clip(full, L.full), L.full),
  ].join('\n');
  files['google-play.md'] = `# ${name}: Google Play\n\n${common(LIM.play)}\n## Formular „Data safety” (sugestii din audit; confirmă tu)\n\n${dsTxt}\n\n## De pregătit\n\n- Politică de confidențialitate: ${priv}\n- Contact: ${sup}\n- Pictogramă 512×512, grafică de prezentare 1024×500, minimum 2 capturi de ecran\n- Chestionar de clasificare de conținut (IARC)\n- Pentru conturi personale noi: test închis cu minimum 12 testeri, 14 zile\n${trader}\n`;
  files['app-store.md'] = `# ${name}: App Store\n\n${field('Nume', clip(title, LIM.appstore.name), LIM.appstore.name)}\n${field('Subtitlu', clip(short, LIM.appstore.subtitle), LIM.appstore.subtitle)}\n${field('Text promoțional', clip(short, LIM.appstore.promo), LIM.appstore.promo)}\n${field('Descriere', clip(full, LIM.appstore.full), LIM.appstore.full)}\n${field('Cuvinte-cheie (separate prin virgulă)', clip([...new Set(title.toLowerCase().split(/\W+/).filter((w) => w.length > 3))].join(','), LIM.appstore.keywords), LIM.appstore.keywords)}\n## Etichete de confidențialitate (sugestii din audit; confirmă tu)\n\n${dsTxt}\n\n## Note pentru recenzent\n\n- Spune ce face aplicația nativ și ce nu poate face un site (offline, fișiere locale, notificări). Aplicațiile care sunt doar un site reambalat sunt respinse (4.2).\n- Cont de test: nu este necesar dacă aplicația nu are autentificare.\n\n## De pregătit\n\n- URL politică de confidențialitate: ${priv}; URL de suport: ${repoUrl || '(pagina de suport)'}\n- Capturi de ecran pentru dimensiunile cerute de Apple; clasificare pe vârstă\n${trader}\n`;
  files['microsoft-store.md'] = `# ${name}: Microsoft Store\n\n${common(LIM.msstore)}\n## Note pentru certificare\n\n- Politica 10.1 cere funcție și valoare distincte: explică ce aduce aplicația față de celelalte aplicații ale tale.\n- Informații de confidențialitate: ${priv}\n\n## Sugestii pentru declarații\n\n${dsTxt}\n\n## De pregătit\n\n- Pictograme și capturi de ecran; clasificare IARC; categoria potrivită\n`;
  files['alte-magazine.md'] = `# ${name}: alte magazine\n\n${common(LIM.generic)}\n## Fișiere de metadate\n\n- F-Droid / IzzyOnDroid: \`fastlane/metadata/android/<limbă>/{title,short_description,full_description}.txt\` (auditul le poate crea)\n- Flathub: \`*.metainfo.xml\` cu descriere, capturi de ecran și licență\n- Snap: \`snapcraft.yaml\` cu \`summary\` și \`description\`\n- winget: manifest generat de workflow la fiecare versiune\n\n## Date de confidențialitate (sugestii)\n\n${dsTxt}\n`;
  const blockers = findings.filter((f) => f.sev === 'blocant').map((f) => `- ${f.msg}`);
  files['LEAGA-ME.md'] = `# ${name}: înainte de trimitere\n\n${blockers.length ? '## Probleme blocante din audit\n\n' + blockers.join('\n') : 'Auditul nu a găsit probleme blocante.'}\n\n${warns.map((w) => `> ${w}`).join('\n')}\n\nVerifică toate câmpurile în consola magazinului: regulile și limitele se schimbă.\n`;
  return { files, warnings: warns, limits: LIM };
}
