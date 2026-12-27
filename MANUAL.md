# PECETE — semnare gratuită de release pentru toate aplicațiile

Kit fără dependențe (Node, GitHub Actions). Licență recomandată: Apache-2.0 (antetele SPDX sunt incluse; adaugă fișierul LICENSE).

## Interfața grafică (cea mai simplă cale)
1. Instalează Node.js (24 sau mai nou) și GitHub CLI, apoi rulează `gh auth login --scopes repo,workflow`.
2. Pornește `porneste-pecete.sh` (Linux/macOS) sau `porneste-pecete.bat` (Windows), ori `node pecete.mjs gui`.
3. În browser: conectare, generează cheia, bifează aplicațiile, apasă „Instalează semnarea”.

Pentru fiecare depozit ales, PECETE scrie `.github/workflows/pecete-sign.yml`, trimite cheia ca secret (`PECETE_KEY`, plus cele trei secrete Android pentru depozitele Android) și, la cerere, pornește semnarea ultimei versiuni. De atunci, fiecare versiune publicată sau etichetă `v*` este semnată automat.

Securitate: serverul ascultă doar pe 127.0.0.1, cere un jeton nou la fiecare pornire și folosește sesiunea `gh` existentă. Commit-urile apar ca `alexio@trom.tf` (schimbi cu `PECETE_GIT_EMAIL` și `PECETE_GIT_NAME`). Cheile stau în `~/.pecete` (schimbi cu `PECETE_HOME`).

## Ce face
| Platformă | Ce primește | Încredere din partea sistemului de operare |
|---|---|---|
| Android | APK semnat cu keystore propriu (`apksigner`) | Da, pentru instalare directă, F-Droid, IzzyOnDroid |
| Linux | `cosign` fără chei + semnătură Ed25519 + atestare | Verificare manuală sau în depozite |
| Windows | Atestare + semnături; Authenticode prin SignPath/Certum separat | Doar cu certificat de la o autoritate |
| macOS | Semnare ad-hoc + atestare | Nu elimină Gatekeeper (cere Developer ID) |
| iOS | Atestare + sideload (AltStore/SideStore) | Nu |

Important: nimic din acest kit nu face Windows SmartScreen sau Gatekeeper să accepte automat aplicația. Pentru asta ai nevoie de o autoritate recunoscută (SignPath Foundation, Certum, Apple). Kitul face ca fiecare fișier publicat să fie verificabil criptografic, automat și gratuit.

## Pornire (10 minute)
1. `node pecete.mjs keygen --out chei` → publică `pecete.pub` în repo și pe chiuta.ro; pune `pecete.key` în secretul GitHub `PECETE_KEY` și fă copie offline.
2. Android: `keytool -genkeypair -v -keystore release.jks -alias release -keyalg RSA -keysize 4096 -validity 10000`, apoi `base64 -w0 release.jks` în secretul `ANDROID_KEYSTORE_B64`, plus `ANDROID_KEYSTORE_PASSWORD` și `ANDROID_KEY_ALIAS`. Fă copie de rezervă: dacă pierzi cheia, nu mai poți actualiza aplicația.
3. Copiază `examples/release.yml` în fiecare aplicație, adaptează build-ul și pune tag `v1.0.0`.
4. Utilizatorii verifică: `node pecete.mjs verify --pub pecete.pub .` sau `gh attestation verify FISIER -R chiuta/APLICATIE`, sau `cosign verify-blob --bundle F.sigstore.json --certificate-identity-regexp 'https://github.com/chiuta/.*' --certificate-oidc-issuer https://token.actions.githubusercontent.com F`.

## Adăugiri gratuite pentru încredere reală
- **Windows:** cerere la SignPath Foundation (depozit public, licență OSI, fără dual-licensing); după aprobare adaugi pasul lor în `release.yml`. `tools/windows-selfsigned.ps1` creează un certificat propriu pentru PC-urile pe care îl declari de încredere.
- **Microsoft Store:** cont de dezvoltator gratuit, Store-ul semnează pachetul (conform documentației Microsoft).
- **Apple:** taxa de 99 USD se poate renunța doar pentru entități juridice nonprofit, educaționale sau guvernamentale, cu număr D-U-N-S, nu pentru persoane fizice, și doar pentru aplicații gratuite.

## Distribuție fără avertismente SmartScreen și Gatekeeper
Avertismentele apar doar pentru fișiere marcate de browser (Mark of the Web pe Windows, atributul de carantină pe macOS). Interfața adaugă în fiecare depozit `.pecete/install.sh` și `.pecete/install.ps1`, care descarcă ultima versiune fără acel marcaj, verifică semnătura Ed25519 și suma SHA-256 și instalează în contul utilizatorului:

    curl -fsSL https://raw.githubusercontent.com/OWNER/REPO/HEAD/.pecete/install.sh | sh
    irm https://raw.githubusercontent.com/OWNER/REPO/HEAD/.pecete/install.ps1 | iex

Convenție: numele fișierelor din versiune conțin sistemul (`windows`, `linux`, `macos`) și arhitectura (`x86_64`, `aarch64`), de ex. `brazda-linux-x86_64.tar.gz`. Pe macOS scriptul face și semnare ad-hoc, necesară pe Apple Silicon. Depozitele private nu pot servi scripturile prin raw.githubusercontent.com fără autentificare.

Limite: `install.ps1` nu a putut fi rulat aici (fără PowerShell); `install.sh` a fost testat cu API local, inclusiv respingerea unui fișier modificat. Utilizatorii care descarcă manual din browser tot vor vedea avertismentele.

## Limite cunoscute
- Versiunile acțiunilor (`@v5`, `@v3`) trebuie ridicate la zi (Dependabot).
- Interfața și serverul au fost testate aici cu un `gh` simulat (listare, inspecție, scriere workflow, secrete, pornire); nu au rulat pe contul tău real.
- Workflow-ul nu a putut fi rulat aici (fără acces la depozitele tale); `pecete.mjs` a fost testat local (generare, semnare, verificare, detectarea modificării).


## Publicare automată în magazine (pasul 4 din interfață)

Pasul „Magazine” instalează în fiecare aplicație aleasă câte un workflow `pecete-publish-*.yml`. Datele de acces pleacă direct în secrete GitHub criptate (`gh secret set`), iar identificatorii în variabile (`gh variable set`). Workflow-urile nu pornesc singure: le lansează publicarea în valuri (`rollout tick --execute`, pasul 8) sau tu, manual, din Actions. Astfel „Oprește tot” și limitele zilnice se aplică. Depozitele care au deja workflow-urile vechi trebuie actualizate din pasul 4.

| Magazin | Cost | Automat | Manual, o singură dată |
|---|---|---|---|
| winget | gratuit | actualizări | primul PR în microsoft/winget-pkgs; token clasic cu `public_repo` |
| Microsoft Store | gratuit (individual) | MSIX construit de workflow, apoi `msstore publish` (doar aplicații gratuite) | prima trimitere în Partner Center |
| Google Play | 25 USD | trimitere .aab prin API | prima versiune; cont personal nou: test închis, 12 testeri, 14 zile |
| App Store | 99 USD/an | TestFlight prin API App Store Connect | prima versiune în App Store Connect |
| AltStore | gratuit | sursa `.pecete/altstore.json` din release-uri | utilizatorul adaugă sursa; reînnoire la 7 zile cu Apple ID gratuit |
| Chrome, Firefox, Edge | Chrome: taxă unică | actualizări prin `wepub` | prima trimitere în pagina fiecărui magazin |
| Snap Store | gratuit | complet | `snapcraft register`, `snap/snapcraft.yaml` |
| Flathub, F-Droid, PWABuilder | gratuit | doar instrucțiuni în interfață | manifest / merge request / pachetare PWA |

Starea testării: șabloanele trec `actionlint`, iar interfața și serverul au fost testate cu un `gh` simulat. Workflow-urile nu au rulat pe conturi reale de magazin.

### Magazine adăugate pe 12 decembrie 2026

| Magazin | Cost | Stare în PECETE |
|---|---|---|
| Samsung Galaxy Store | gratuit, dar cere statut de vânzător comercial | workflow `galaxy.yml` (pluginul fastlane `galaxystore`); înregistrarea aplicației rămâne manuală |
| Huawei AppGallery | gratuit | workflow `huawei.yml` (pluginul fastlane `huawei_appgallery_connect`); prima versiune manuală |
| Amazon Appstore | cont gratuit | doar Fire OS și Vega OS; Appstore pentru Android mobil e oprit; fără workflow |
| F-Droid | gratuit | instrucțiuni: merge request în fdroiddata, verificare zilnică a etichetelor |
| IzzyOnDroid, Obtainium | gratuit | funcționează din release-urile GitHub |
| Aptoide, AltStore PAL, Epic, Onside | variază | doar instrucțiuni |
| Homebrew, Scoop, Chocolatey | gratuit | doar instrucțiuni |

Workflow-urile Huawei și Galaxy Store nu au rulat pe conturi reale; numele pluginurilor vin din documentația oficială.

### Jocuri și alte magazine (12 decembrie 2026, ora 13:30)

itch.io are workflow automat (`itch.yml`, butler). Steam, Epic Games Store, GOG, Game Jolt, CrazyGames, ID@Xbox, Xiaomi GetApps, OPPO, vivo, ONE Store, Uptodown și APKPure apar doar ca instrucțiuni în pasul „Magazine”. Workflow-ul itch.io nu a rulat pe un cont real.

## Audit, conturi și seif (pașii 5 și 6)

- `node pecete.mjs audit [--fix] [--out DIR] DIRECTOR` verifică o aplicație față de cerințele magazinelor (licență, politică de confidențialitate, secrete în cod, dependențe Google, targetSdk Android, manifeste de extensii, metadate fastlane, Cargo.toml, manifest web). `--fix` adaugă doar fișiere lipsă: ciorne pentru PRIVACY.md, metadate fastlane și manifest web. Pentru fiecare aplicație scrie și un prompt de reparații, pe care îl dai unei sesiuni Claude Code deschise în depozit.
- Pasul 5 din interfață rulează auditul pe aplicațiile alese și ține evidența conturilor, cu linkuri către paginile de înscriere. Conturile se creează manual: fiecare magazin cere verificare de identitate, plată sau acceptarea termenilor.
- Pasul 6 este un seif local, `~/.pecete/vault.enc`, criptat cu scrypt și AES-256-GCM. Se blochează după 10 minute. Parola principală nu se poate recupera, deci păstrează o copie a fișierului. Parola și codul TOTP se copiază în clipboard, care se golește după 20 de secunde. Completarea formularelor de login nu e automată.

## Ghid pas cu pas (pasul 7)

Pentru fiecare aplicație și magazin, ghidul afișează pașii în ordine: audit, release, cont, pașii manuali ai magazinului, instalarea workflow-ului cu secretele, o rulare de probă și verificarea rezultatului. Auditul, release-ul, contul, workflow-ul, secretele, variabilele și ultima rulare se verifică singure prin `gh`; restul se bifează de tine. Pasul următor este evidențiat. Progresul se salvează în `~/.pecete/accounts.json`.


## Plan de publicare în valuri (pasul 8)

Nu trimite 196 de aplicații deodată. `rollout.mjs` împarte aplicațiile în valuri mici pe magazin, cu plafoane zilnice și săptămânale, pauze de observare, trimitere doar luni–joi și întrerupătoare automate (respingeri, avertisment de cont, erori de workflow, fișierul `~/.pecete/HALT`). Detalii și strategie în `PLAN-PUBLICARE.md`. În linia de comandă: `node pecete.mjs rollout status|tick [--execute]|halt|resume`.

## Pașii 9 și 10 (a doua rundă)

**Unelte (9):** asemănare între aplicații, colecție într-o singură aplicație, kituri de trimitere pe magazin, pagină de descărcări verificate. **Siguranță (10):** cheia protejată cu parolă, chei pe aplicație cu rotație și revocare, fixarea acțiunilor pe SHA, aprobare manuală, mod PR, alerte, jurnal, copie de rezervă criptată, verificarea kitului, șabloane de recuperare. Fiecare funcție are în interfață explicația ei.

Cerințe: Node.js 24 sau mai nou. Rulare teste: `npm test`. Verificarea kitului: `node pecete.mjs selfcheck`. Lansare: `node pecete.mjs manifest [cheie-privată.pem]`.

## Audit adversarial

`AUDIT-ADVERSARIAL.md` listează ce s-a găsit și reparat, ce a rămas deschis și ce lipsește. Interfața se deschide acum cu o adresă care conține o cheie de unică folosință, afișată în terminal; dacă o închizi, repornește PECETE.


## Adăugat în runda 3 (pasul 9 din interfață)

- **Rezultate din magazine:** `status.mjs`, `templates/pecete-status.yml`. Verificare publică locală sau citire cu credențiale în workflow; actualizează planul (doar înainte).
- **Capturi și pictograme:** `shots.mjs`, necesită Chrome, Chromium sau Edge (variabila `PECETE_BROWSER` pentru altă cale).
- **Traduceri:** `translate.mjs`, motor local (LibreTranslate, Ollama sau comandă); rezultate în `~/.pecete/translations/<aplicație>/` în structură fastlane, cu `REVIZUIRE.md`.
- **Canale independente:** `channels.mjs`, `templates/channels/`. Fișiere în `~/.pecete/channels/`.

Limitele cinstite sunt în `AUDIT-ADVERSARIAL.md`, secțiunea „Runda 3”.


## Adăugat în runda 4

Pasul 8: buton „Reîncearcă eșecurile trecătoare”. Pasul 9: control al calității, politică de confidențialitate, build incremental, asistent de completare, tablou de respingeri și pilot. Pasul 10: memento și sănătate. Linia de comandă: `node pecete.mjs health` (cod de ieșire 1 la probleme grave), potrivită pentru cron sau Programatorul de activități.
