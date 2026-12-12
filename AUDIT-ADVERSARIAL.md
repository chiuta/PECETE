# Audit adversarial PECETE, 12 decembrie 2026

Metodă: am citit tot codul (server, seif, audit, rollout, scoring, scripturi de instalare, workflow-uri) ca un atacator și am scris teste ostile pentru fiecare ipoteză. Nimic nu a fost rulat pe GitHub real sau pe conturi de magazine; serverul a fost testat cu un `gh` simulat, iar instalatorul `install.sh` cu un server de versiuni simulat. `install.ps1` și workflow-urile de magazin nu au fost rulate.

Model de atacator: (1) o pagină web răuvoitoare deschisă în același browser; (2) alt proces sau alt utilizator pe același calculator; (3) un depozit sau un fișier ostil pe care îl auditezi; (4) cineva cu drept de scriere pe un depozit sau pe un release; (5) o acțiune GitHub terță compromisă; (6) greșeli proprii (dublu clic, plan schimbat, pauză de câteva zile).

## A. Găsit și reparat (testat după reparație)

| # | Gravitate | Problemă | Reparație |
|---|---|---|---|
| 1 | Mare | Jetonul interfeței era în pagina servită oricui se conecta la `127.0.0.1`. Orice proces local (sau alt utilizator) îl citea și putea folosi seiful deblocat și `gh`. | Cheie de lansare de unică folosință în adresa afișată în terminal, schimbată cu un cookie `HttpOnly`, `SameSite=Strict`. API-ul cere cookie și jeton. Testat: fără cookie 403, a doua folosire a cheii 403. |
| 2 | Mare | Cele două porniri „azi" simultane (dublu clic, două ferestre) puteau depăși plafoanele: 6 workflow-uri pornite pe winget față de plafonul de 3. | Rulările de tick sunt puse la coadă și starea se reîncarcă de pe disc. Testat cu 3 rulări concurente: 3 pornite. |
| 3 | Mare | Poarta de val era descrisă în plan, dar **nu era aplicată**: după o respingere totală a valului 1, valul 2 putea porni oricum. | Valul următor așteaptă: valul anterior plecat, fără aplicații „în review", perioada de observare trecută și respingerile confirmate cu „Continuă după respingeri". 4 teste. |
| 4 | Mijlocie | Cheia de semnare PECETE_KEY era vizibilă **tuturor pașilor** din workflow, inclusiv acțiunilor terțe (checkout, cosign, attest). O acțiune compromisă o putea citi. | Secretele sunt acum doar pe pasul care le folosește. `actionlint` trece. |
| 5 | Mijlocie | Instalatorul accepta o versiune **veche, semnată corect, reîncărcată ca „ultima"** (atac de revenire la o versiune vulnerabilă). | Semnătura acoperă acum și eticheta versiunii (`PECETE-TAG`). Testat: replay, versiune fără etichetă și binar modificat sunt respinse. |
| 6 | Mijlocie | Fără `node` și fără `openssl`, instalatorul continua doar cu suma SHA-256 luată de pe același server (fără protecție reală). | Refuză implicit; continuă doar cu `PECETE_ALLOW_UNVERIFIED=1`. |
| 7 | Mijlocie | Nume de depozit ostil în cereri (`--help`, `a/b/../../user`, `x/y;rm -rf`) ajungea în argumentele `gh` și în căi de API. | Validare strictă la citirea cererii și pe parametrii GET. Testat: 400. |
| 8 | Mijlocie | Auditul se bloca **12,4 s** pe un fișier HTML ostil (expresie regulată cu revenire pătratică). Un depozit ostil putea bloca auditul. | Cuantificatori limitați și plafon total de citire de 24 MB. Același fișier: 46 ms. |
| 9 | Mijlocie | Auditul nu detecta chei private ca fișiere (`.pem`, `.key`, `.jks`, `.env`, `id_rsa`…), doar în text cunoscut. | Problemă blocantă pe nume de fișiere. Testat. |
| 10 | Mică | Auditul urma legături simbolice și putea citi fișiere din afara depozitului. | Legăturile simbolice sunt ignorate. |
| 11 | Mică | Seiful: parola principală se putea încerca fără limită prin API. Compararea jetonului nu era în timp constant. | După 5 greșeli, blocare crescătoare (429). `timingSafeEqual`. |
| 12 | Mică | Antete lipsă: fără politică CSP, fără `nosniff`. Cerere de peste 1 MB lăsa promisiunea nerezolvată. | CSP cu nonce, `nosniff`, `no-referrer`; cererile mari sunt respinse. Interfața a fost retestată în browser sub CSP: 0 erori. |
| 13 | Mică | Un nou plan lăsa activă coada veche: aplicațiile scoase din selecție puteau fi publicate. | Elementele care ies din plan trec în „omis". |
| 14 | Mică | „Reia" din interfață nu funcționa dacă exista fișierul `~/.pecete/HALT`. | „Reia" îl șterge. |

## B. Puncte deschise: stare după a doua rundă (12 decembrie 2026, seara)

Reparat și testat cu serverul real și un `gh` simulat (nu cu GitHub real):

1. **Acțiuni terțe nefixate** → fixate pe SHA la instalare și la publicare (`pins.mjs`), plus Dependabot. Dacă un SHA nu poate fi aflat, acțiunea rămâne pe etichetă, cu avertisment.
2. **O singură cheie pentru toate aplicațiile** → cheie derivată pe aplicație (HKDF din cheia principală), registru, rotație și revocare, listă de revocări pe pagina de descărcări.
3. **Aprobare manuală** → opțional, mediul `pecete-signing` cu tine ca aprobator; dacă planul GitHub nu îl acceptă, PECETE te anunță și revine la secrete de depozit.
4. **Ancora de încredere** → comenzile de instalare afișate și pagina de descărcări includ `PECETE_KEYID` cu amprenta aplicației. Amprenta trebuie totuși publicată de tine pe un canal separat.
5. **„Trimis" = workflow pornit** → `reconcile` citește rularea reală; starea nouă „workflow eșuat" și butonul „Reîncearcă".
6. **Chei necriptate** → protecție cu parolă (scrypt + AES-256-GCM), deblocare în memorie 10 minute; ACL pe Windows prin `icacls` (netestat).
8. **Zile în UTC** → fus orar configurabil (implicit cel al sistemului).
9. **Limite GitHub** → reîncercare cu pauză exponențială la limită de cereri.
10. **Fără copie de rezervă** → copie criptată cu previzualizare a restaurării.
11. **Kit nesemnat** → `MANIFEST.sha256` (+ semnătură opțională), `pecete selfcheck`, buton în interfață.
12. **Scriere directă pe ramura implicită** → mod cu ramură și cerere de îmbinare.

Rămân deschise:

7. `install.ps1` (inclusiv legarea de etichetă și amprentă) nu a fost rulat: nu am PowerShell aici.
- Citirea deciziilor magazinelor prin API-urile lor nu există; deciziile rămân marcate manual.
- Mediul cu aprobare și rotația nu au fost încercate pe GitHub real.
- Imaginea `ubuntu-26.04` nu mai include Java; am adăugat `setup-java`, dar prezența Android build-tools pe imagine nu am putut-o verifica (pasul eșuează cu mesaj clar dacă lipsesc).
- Fișierul de manifest trebuie regenerat la fiecare lansare a kitului (`node pecete.mjs manifest [cheie-privată]`).

## C. Adăugat în a doua rundă (din lista de lipsuri)

1. Detector de asemănare (amprente MinHash pe cod, text și fișiere) cu penalizări în clasament și detecția automată a funcțiilor native.
2. Aplicație-colecție (PWA offline, căutare, favorite, import/export) din aplicațiile HTML.
4. Funcții native detectate automat (12 categorii de semnale).
5. Kituri de trimitere: texte la limitele de caractere și răspunsuri sugerate pentru formularele de confidențialitate, din ce găsește auditul. Declarația de comerciant UE este doar o reamintire.
8. Jurnal local fără secrete și alerte (desktop, ntfy).
9. Șabloane de recuperare (Google Play, App Store, Microsoft Store).
10. Teste automate (`npm test`, 9 suite) și CI.
- Pagină de descărcări verificate.

## Runda 3: cele trei lipsuri au fost implementate

1. **Citirea rezultatelor din magazine** (`status.mjs`, GUI pasul 9). Verificări publice fără credențiale (Apple, Google Play, F-Droid, IzzyOnDroid, Snap, Firefox AMO, Microsoft Store) și citire cu credențiale printr-un workflow (`templates/pecete-status.yml`) care folosește secretele din GitHub, niciodată câmpuri din interfață. Rezultatele mută planul de publicare doar înainte; „publicată” nu este coborâtă. Testat pe servere simulate (semnături JWT ES256/RS256 verificate), nu pe conturi reale.
   *Limite.* API-ul Google Play nu expune respingerile. Huawei: valoarea `releaseState` se afișează brută, necunoscută. Amazon și Samsung nu se citesc automat. API-ul Microsoft este cel vechi (unele aplicații primesc 409). Formele răspunsurilor vin din documentația publică.
2. **Capturi de ecran, pictograme și traduceri** (`shots.mjs`, `translate.mjs`). Capturi cu Chrome/Chromium/Edge la dimensiunile Play, App Store, Microsoft Store (dimensiuni verificate pe fișierele rezultate). Traduceri doar cu motor local sau propriu (LibreTranslate, Ollama, comandă); serverul la distanță cere acord explicit; adresele, comenzile și glosarul sunt protejate; totul este marcat „de revizuit”. *Limite.* Nu am rulat un LibreTranslate sau Ollama real, doar un server simulat; calitatea traducerilor trebuie citită de un om; pictograma generică este doar o rezervă.
3. **Canale independente** (`channels.mjs`). Generează Obtainium, Scoop, Homebrew Cask, AUR, sursă AltStore; workflow-uri pentru depozit F-Droid propriu și oglindă Codeberg/GitLab; tabel de acoperire. *Limite.* Workflow-urile F-Droid și de oglindă nu au rulat pe GitHub real; formatele Obtainium/AltStore nu au fost încercate în aplicațiile respective; sumele SHA256 vin din fișierul SHA256SUMS al versiunii.

Rămân deschise: conturile de magazin și verificările lor rămân manuale; nicio parte nu a fost probată cu un magazin real.

## D. Ce nu am putut verifica

Nimic din GitHub real, nimic din conturi de magazin, nicio regulă actuală a magazinelor dincolo de căutările de azi, niciun test pe Windows sau macOS, nicio verificare de SHA-uri pentru acțiuni. Plafoanele și scorurile sunt euristici ale PECETE, nu date de la magazine.


## Runda 4: optimizările propuse, implementate

- **Controlul calității** (`compliance.mjs`, `a11y.mjs`). Semnalează formulări riscante în titlu și descrieri (afirmații medicale, garanții, mărci, nume de magazine în titlu, cuvinte repetate, subiecte sensibile fără mențiune) și probleme de accesibilitate în paginile HTML. *Limite:* regulile sunt euristici, nu regulile oficiale; verificarea de accesibilitate este statică și nu înlocuiește testul cu cititor de ecran.
- **Politică de confidențialitate** (`privacy.mjs`), română și engleză, din faptele auditului; ce nu se știe rămâne „[de completat]”. Publicarea în `docs/` cere confirmare și activarea manuală a GitHub Pages.
- **Build incremental** (`buildcache.mjs`): ce are cod nou față de ultimul commit marcat ca semnat. Dacă commitul nu poate fi citit, aplicația se tratează ca schimbată.
- **Reîncercări automate** (`retry.mjs`): repornește doar eșecurile care arată a problemă trecătoare (rețea, limită de cereri), maximum două ori, cu pauză între încercări. Erorile de cod sau de credențiale nu se reiau.
- **Memento și sănătate** (`memento.mjs`, `health.mjs`): termene (chei, certificate, domenii, test de restaurare), verificarea integrității kitului, vârsta copiei de rezervă, cheia necriptată. Rulează singură la 6 ore cât timp interfața e deschisă și din linia de comandă: `node pecete.mjs health`. *Limită:* nu poate afla singură datele de expirare din conturile tale; le pui tu.
- **Asistent de completare** (`assistant.mjs`): pași ordonați pe magazin, cu valori de copiat și progres. Nu creează conturi și nu completează formulare în locul tău.
- **Tablou de respingeri, calibrare și pilot** (`dash.mjs`): cauzele respingerilor, alertă la cauze repetate, comparația scor prezis / rezultat real (cu mesaj explicit sub 10 decizii) și trei aplicații-pilot de tipuri diferite.
- **Glosar comun de traduceri**: termenii din configurația motorului se protejează la toate aplicațiile.

*Neînlocuibil de cod:* probarea pe conturi reale de magazin. Pilotul și calibrarea sunt mecanismul prin care euristicile PECETE se corectează cu rezultate reale.
