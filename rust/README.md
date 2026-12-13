# PECETE în Rust

Port în Rust al kitului PECETE (CLI + interfață locală), fără dependențe de Node la rulare.
Formatele sunt compatibile bit cu bit cu varianta Node: `SHA256SUMS`, `SHA256SUMS.sig`, `PECETE.json`,
chei PEM, seiful, fișierele sigilate (`scrypt`+AES-GCM), cheile per depozit (HKDF) și starea lansării.

```sh
cd rust
cargo build --release
target/release/pecete gui            # interfața locală (http://127.0.0.1:7733, cheie de lansare unică)
target/release/pecete sign|verify|audit|rank|rollout|health|selfcheck|manifest|keygen
cargo test --release
```

## Ce este portat
Chei, semnare/verificare, audit cu reparații, clasament, plan de lansare (limite, pauze, oprire de urgență),
seif cu TOTP, copii de rezervă, jurnal, memento, ghiduri, instalare/publicare prin `gh`, server local cu aceleași
protecții ca varianta Node (doar 127.0.0.1, verificare Host, cheie de lansare unică, cookie, jeton, CSP cu nonce).

## Portat ulterior
Colecție, kit și asistent de depunere, stare din API-urile magazinelor (publice și private, JWT ES256/RS256),
capturi de ecran (Chrome fără interfață), traduceri (motoare locale), canale independente, scanări de calitate
și confidențialitate, build incremental, notificări ntfy (acceptă atât `ntfyUrl`/`ntfyTopic`, cât și `ntfy.url`/`ntfy.topic`).

## Nou în 2.1.0 (doar în varianta Rust)
- Server întărit: corpul cererii se citește abia după autentificare, încadrare HTTP strictă, limită de conexiuni, scriere atomică cu drepturi 0600, blocare după încercări greșite fără cursă, blocarea automată a seifului pe un fir propriu, restaurare în două faze cu `.bak`.
- `pecete journal verify`: jurnal cu lanț de hash. Detectează modificări, ștergeri și reordonări; nu dovedește autorul și nu oprește rescrierea completă a lanțului de către cineva cu acces la fișier. Jurnalele vechi, fără lanț, rămân valide.
- `pecete verifier <out.html>`: pagină unică, offline, care verifică semnătura Ed25519 și sumele SHA-256 în browser. Dovedește integritatea față de cheia dată, nu identitatea editorului. Netestată într-un browser real.
- `pecete drill`: simulare de rotire a cheilor într-un dosar temporar (SIMULARE), fără a atinge registrul real, GitHub sau secretele.
- `pecete siglog add|root|check`: registru Merkle local al semnăturilor, cu un singur martor; nu înlocuiește Sigstore.
- `pecete rehearse <audit.json> <magazin>` și `/api/rehearsal`: repetiție a respingerilor (PASS / RISK / UNKNOWN), pe euristici, nu pe reguli oficiale; nu trimite nimic.

## Ce NU este portat
Rutele `/api/__*` de dezvoltare. Notă: varianta Node salvează setările ntfy ca `ntfyUrl`/`ntfyTopic`, dar `journal.mjs`
citește `cfg.ntfy.url`, deci acolo ntfy nu pornește din setările interfeței; varianta Rust le acceptă pe ambele.

## Ce a fost verificat
Interoperare cu Node (semnături identice byte cu byte, seif, sigilii, HKDF, TOTP RFC 6238), audit, clasament
și plan identice pe mostre, răspunsuri API identice cu serverul Node pe rutele comparate, test de acces
al serverului, module auxiliare comparate cu Node (calitate, canale, traduceri, colecție, capturi cu Chrome real,
stare cu magazin simulat). Rutele GUI noi au doar teste de validare, nu rulări reale pe GitHub. Nu a fost testat cu conturi reale de magazin; SmartScreen/Gatekeeper tot nu acceptă nimic automat.
