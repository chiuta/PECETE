// SPDX-License-Identifier: Apache-2.0
// Canale de distribuție care NU depind de un cont de magazin: dacă Google, Apple sau Microsoft îți suspendă contul,
// utilizatorii tăi tot pot instala și actualiza aplicațiile. Generează fișierele pentru fiecare canal din versiunile GitHub.
// app: { repo, tag, desc, license, homepage, date, assets:[{name,url,size}], sums:{fișier:sha256}, pkg?, name? }
const lc = (s) => String(s || '').toLowerCase();
const nameOf = (a) => a.name || a.repo.split('/')[1];
const slug = (a) => lc(nameOf(a)).replace(/[^a-z0-9]+/g, '-').replace(/^-|-$/g, '');
const ver = (a) => String(a.tag || '0').replace(/^v/i, '');
const pick = (a, re) => (a.assets || []).find((x) => re.test(x.name) && !/\.(sig|sigstore\.json)$|SHA256SUMS|PECETE/i.test(x.name));
const sum = (a, f) => a.sums?.[f.name] || '';
const owner = (a) => a.repo.split('/')[0];

export const CHANNELS = [
  { id: 'obtainium', name: 'Obtainium (Android, direct din GitHub)', kinds: ['android'], needs: 'un APK în versiune' },
  { id: 'scoop', name: 'Scoop (Windows)', kinds: ['rust', 'node', 'other'], needs: 'un .exe, .msi sau .zip pentru Windows în versiune' },
  { id: 'homebrew', name: 'Homebrew Cask (macOS)', kinds: ['rust', 'node', 'other'], needs: 'un .dmg sau .zip pentru macOS în versiune' },
  { id: 'aur', name: 'AUR (Arch Linux)', kinds: ['rust', 'node', 'other'], needs: 'un .tar.gz sau AppImage pentru Linux în versiune' },
  { id: 'altstore', name: 'Sursă AltStore / SideStore (iOS)', kinds: ['ios'], needs: 'un .ipa în versiune' },
  { id: 'fdroid-repo', name: 'Depozit F-Droid propriu (GitHub Pages)', kinds: ['android'], needs: 'APK-uri în versiuni și cheie de depozit' },
  { id: 'mirror', name: 'Oglindă a codului (Codeberg / GitLab)', kinds: ['*'], needs: 'un cont și un jeton de acces la oglindă' },
  { id: 'site', name: 'Pagină proprie de descărcări', kinds: ['*'], needs: 'o versiune publicată (pasul 9)' },
  { id: 'github', name: 'Versiuni GitHub semnate (PECETE)', kinds: ['*'], needs: 'semnarea instalată (pasul 3)' },
];

export function scoop(a) {
  const f = pick(a, /(win|windows|x64|amd64)[^/]*\.(zip|exe|msi)$|\.(exe|msi)$/i) || pick(a, /\.zip$/i); if (!f) return null;
  const m = { version: ver(a), description: (a.desc || nameOf(a)).slice(0, 200), homepage: a.homepage || `https://github.com/${a.repo}`, license: a.license || 'Apache-2.0',
    architecture: { '64bit': { url: f.url, hash: sum(a, f) } }, checkver: 'github',
    autoupdate: { architecture: { '64bit': { url: f.url.replace(a.tag, '$version').replace(ver(a), '$version') } } } };
  if (/\.exe$/i.test(f.name)) m.bin = f.name; 
  return { file: `bucket/${slug(a)}.json`, content: JSON.stringify(m, null, 2) + '\n', missingHash: !sum(a, f) };
}
export function homebrew(a) {
  const f = pick(a, /(mac|darwin|osx|universal)[^/]*\.(dmg|zip)$|\.dmg$/i); if (!f) return null;
  const n = nameOf(a);
  return { file: `Casks/${slug(a)}.rb`, missingHash: !sum(a, f), warn: 'Numele pachetului .app este presupus; corectează linia „app”.', content:
`cask "${slug(a)}" do
  version "${ver(a)}"
  sha256 "${sum(a, f) || 'COMPLETEAZA_SHA256'}"

  url "${f.url.replace(ver(a), '#{version}')}"
  name "${n}"
  desc "${(a.desc || n).replace(/"/g, "'").slice(0, 120)}"
  homepage "${a.homepage || 'https://github.com/' + a.repo}"

  app "${n}.app"
end
` };
}
export function aur(a) {
  const f = pick(a, /(linux|x86_64|amd64)[^/]*\.(tar\.gz|tgz|appimage)$|\.appimage$/i); if (!f) return null;
  const n = slug(a), isApp = /appimage$/i.test(f.name);
  return { file: `${n}-bin/PKGBUILD`, missingHash: !sum(a, f), content:
`# Maintainer: ${owner(a)}
pkgname=${n}-bin
pkgver=${ver(a).replace(/-/g, '_')}
pkgrel=1
pkgdesc="${(a.desc || nameOf(a)).replace(/"/g, "'").slice(0, 100)}"
arch=('x86_64')
url="${a.homepage || 'https://github.com/' + a.repo}"
license=('${a.license || 'Apache-2.0'}')
provides=('${n}')
conflicts=('${n}')
source=("${f.url.replace(ver(a), '${pkgver}')}")
sha256sums=('${sum(a, f) || 'SKIP'}')

package() {
${isApp ? `  install -Dm755 "$srcdir/${f.name}" "$pkgdir/usr/bin/${n}"` : `  install -Dm755 "$srcdir/${n}" "$pkgdir/usr/bin/${n}"`}
}
` , warn: isApp ? '' : 'Verifică numele executabilului din arhivă în funcția package().' };
}
export function obtainium(apps) {
  const list = apps.filter((a) => pick(a, /\.apk$/i)).map((a) => ({ id: a.pkg || `${lc(owner(a))}.${slug(a).replace(/-/g, '')}`, url: `https://github.com/${a.repo}`, author: owner(a), name: nameOf(a), preferredApkIndex: 0,
    additionalSettings: JSON.stringify({ includePrereleases: false, fallbackToOlderReleases: true, verifyLatestTag: false, trackOnly: false }), categories: [] }));
  return { file: 'obtainium-import.json', content: JSON.stringify({ apps: list }, null, 2) + '\n', count: list.length,
    warn: 'Identificatorul pachetului (id) este presupus dacă nu l-ai dat; Obtainium îl corectează după prima verificare.' };
}
export function altstore(apps, { name = 'Aplicațiile mele', identifier, tint = '#c8394f' } = {}) {
  const items = apps.map((a) => { const f = pick(a, /\.ipa$/i); if (!f) return null;
    return { name: nameOf(a), bundleIdentifier: a.pkg || `${lc(owner(a))}.${slug(a).replace(/-/g, '')}`, developerName: owner(a), subtitle: (a.desc || '').slice(0, 60), localizedDescription: a.desc || nameOf(a), iconURL: a.iconUrl || '', tintColor: tint, screenshotURLs: [],
      versions: [{ version: ver(a), date: a.date || new Date().toISOString().slice(0, 10), downloadURL: f.url, size: f.size || 0, localizedDescription: `Versiunea ${ver(a)}`, minOSVersion: '15.0' }] }; }).filter(Boolean);
  return { file: 'altstore-source.json', content: JSON.stringify({ name, identifier: identifier || 'ro.chiuta.sursa', sourceURL: '', apps: items, news: [] }, null, 2) + '\n', count: items.length };
}

/** Tabel de acoperire: pe fiecare aplicație, ce canale independente sunt posibile cu fișierele de acum. */
export function coverage(apps, configured = {}) {
  return apps.map((a) => {
    const has = { obtainium: !!pick(a, /\.apk$/i), scoop: !!scoop(a), homebrew: !!homebrew(a), aur: !!aur(a), altstore: !!pick(a, /\.ipa$/i) };
    const ch = CHANNELS.map((c) => {
      const ok = c.id in has ? has[c.id] : c.id === 'github' ? !!(a.assets || []).some((x) => /SHA256SUMS\.sig$/.test(x.name)) : c.id === 'site' ? !!a.tag : null;
      const on = !!configured[a.repo]?.[c.id];
      return { id: c.id, possible: ok, configured: on };
    });
    const independent = ch.filter((c) => c.possible && c.id !== 'mirror').length;
    return { repo: a.repo, tag: a.tag, channels: ch, independent, risk: independent >= 2 ? 'acoperit' : independent === 1 ? 'un singur canal' : 'doar magazine' };
  });
}

/** Șablon pentru depozit F-Droid propriu, publicat pe GitHub Pages (netestat pe GitHub real). */
export const FDROID_REPO_YML = `# Generat de PECETE. Construiește un depozit F-Droid propriu din APK-urile versiunilor și îl publică pe GitHub Pages.
# Cheia depozitului (nu cheia APK-urilor) se pune în secretele FDROID_KEYSTORE_B64, FDROID_KEYSTORE_PASS.
# SPDX-License-Identifier: Apache-2.0
name: PECETE F-Droid repo
on:
  workflow_dispatch:
  release:
    types: [published]
permissions:
  contents: read
  pages: write
  id-token: write
concurrency:
  group: pecete-fdroid-pages
  cancel-in-progress: false
jobs:
  build:
    runs-on: ubuntu-26.04
    env:
      GH_TOKEN: \${{ github.token }}
      KS_B64: \${{ secrets.FDROID_KEYSTORE_B64 }}
      KS_PASS: \${{ secrets.FDROID_KEYSTORE_PASS }}
    steps:
      - uses: actions/setup-python@v6
        with: { python-version: '3.13' }
      - uses: actions/setup-java@v5
        with: { distribution: temurin, java-version: '21' }
      - name: Pregătește depozitul
        run: |
          if [ -z "$KS_B64" ] || [ -z "$KS_PASS" ]; then echo "Lipsesc secretele FDROID_KEYSTORE_B64 și FDROID_KEYSTORE_PASS."; exit 1; fi
          pip install fdroidserver
          mkdir -p fdroid/repo && cd fdroid
          echo "$KS_B64" | base64 -d > keystore.jks
          cat > config.yml <<CFG
          repo_url: https://\${{ github.repository_owner }}.github.io/\${{ github.event.repository.name }}/repo
          repo_name: \${{ github.repository_owner }}
          repo_description: Depozit F-Droid propriu, generat de PECETE.
          keystore: keystore.jks
          repo_keyalias: repo
          keystorepass: $KS_PASS
          keypass: $KS_PASS
          CFG
          gh release download --repo "\${{ github.repository }}" --pattern '*.apk' --dir repo || true
          fdroid update --create-metadata
          rm -f keystore.jks config.yml
      - uses: actions/upload-pages-artifact@v4
        with: { path: fdroid }
      - uses: actions/deploy-pages@v4
`;
export const MIRROR_YML = `# Generat de PECETE. Oglindește depozitul pe Codeberg sau GitLab la fiecare modificare, ca plasă de siguranță.
# Secrete: MIRROR_URL (https://codeberg.org/utilizator/depozit.git), MIRROR_USER, MIRROR_TOKEN.
# SPDX-License-Identifier: Apache-2.0
name: PECETE mirror
on:
  push:
    branches: ['**']
    tags: ['**']
  workflow_dispatch:
permissions:
  contents: read
jobs:
  mirror:
    runs-on: ubuntu-26.04
    steps:
      - uses: actions/checkout@v5
        with: { fetch-depth: 0 }
      - name: Împinge oglinda
        env:
          MIRROR_URL: \${{ secrets.MIRROR_URL }}
          MIRROR_USER: \${{ secrets.MIRROR_USER }}
          MIRROR_TOKEN: \${{ secrets.MIRROR_TOKEN }}
        run: |
          if [ -z "$MIRROR_URL" ] || [ -z "$MIRROR_TOKEN" ]; then echo "Lipsesc secretele oglinzii."; exit 1; fi
          AUTH=$(printf '%s:%s' "\${MIRROR_USER:-oauth2}" "$MIRROR_TOKEN" | base64 -w0)
          echo "::add-mask::$AUTH"
          git -c "http.extraheader=Authorization: Basic $AUTH" push --prune "$MIRROR_URL" '+refs/heads/*:refs/heads/*' '+refs/tags/*:refs/tags/*'
`;
