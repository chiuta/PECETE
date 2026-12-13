<p align="center"><img src="docs/seal.svg" width="148" alt="PECETE"></p>

# PECETE

**Pune pecetea pe fiecare versiune. Publică fără respingeri.**

**Română** · [English](README.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Русский](README.ru.md) · [Български](README.bg.md) · [Српски](README.sr.md) · [Македонски](README.mk.md) · [Polski](README.pl.md) · [Čeština](README.cs.md) · [Slovenčina](README.sk.md) · [Hrvatski](README.hr.md) · [Shqip](README.sq.md) · [Ελληνικά](README.el.md) · [Հայերեն](README.hy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Romani čhib](README.rmy.md) · [Русиньскый язык](README.rue.md) · [ייִדיש](README.yi.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

PECETE semnează toate aplicațiile tale de pe GitHub pentru fiecare sistem de operare, apoi le duce în magazine în valuri atente. Gratuit, local și open source.

**[Descarcă PECETE](https://github.com/chiuta/pecete/releases/latest)** · [Citește manualul](MANUAL.md) · [pecete.chiuta.ro](https://pecete.chiuta.ro/ro/)

## Ce face PECETE

- **Semnare peste tot**. Chei Ed25519 pe aplicație, keystore Android și atestări, verificate chiar de instalatoare.
- **Chei care rămân ale tale**. Criptate pe disc, niciodată scrise în interfață, trimise la GitHub doar ca secrete, cu pas de aprobare.
- **Valuri, nu potop**. Plafoane zilnice, perioade de observare și oprire de urgență: o sută de trimiteri nu arată ca spam.
- **Toate magazinele**. Peste douăzeci de magazine, cu ghiduri pas cu pas, kituri de trimitere și aplicații ordonate după șansa de acceptare.
- **Citește rezultatele**. Verifică starea din magazine și avansează planul singur, cu pauză după respingeri.
- **Capturi de ecran și 27 de limbi**. Capturi la dimensiunile magazinelor, pictograme și traducere automată locală pentru fiecare listare.
- **Plasă de siguranță în afara magazinelor**. Obtainium, Scoop, Homebrew, AUR, AltStore, propriul depozit F-Droid și oglinzi ale codului.
- **Calitate înainte de trimitere**. Semnalează formulări riscante și lacune de accesibilitate și scrie politica de confidențialitate din auditul tău real.

## Capturi de ecran și 27 de limbi

[![PECETE](docs/film/pecete-ro.jpg)](docs/film/pecete-ro.mp4)

<p align="center"><img src="docs/shots/gui-03.png" width="49%" alt=""> <img src="docs/shots/gui-09.png" width="49%" alt=""></p>

## Descarcă PECETE

Alege sistemul tău. Fiecare pachet include deja Node.js, deci nu ai nimic altceva de instalat.

| | |
|---|---|
| **Windows** | [x64](https://github.com/chiuta/pecete/releases/download/v2.1.0/PECETE-2.1.0-windows-x64.zip) · [ARM64](https://github.com/chiuta/pecete/releases/download/v2.1.0/PECETE-2.1.0-windows-arm64.zip) |
| **macOS** | [Apple Silicon](https://github.com/chiuta/pecete/releases/download/v2.1.0/PECETE-2.1.0-macos-arm64.tar.gz) · [Intel](https://github.com/chiuta/pecete/releases/download/v2.1.0/PECETE-2.1.0-macos-x64.tar.gz) |
| **Linux** | [x64](https://github.com/chiuta/pecete/releases/download/v2.1.0/PECETE-2.1.0-linux-x64.tar.gz) · [ARM64](https://github.com/chiuta/pecete/releases/download/v2.1.0/PECETE-2.1.0-linux-arm64.tar.gz) |
| **Telefon și tabletă** | [Android · Termux](https://github.com/chiuta/pecete/blob/main/INSTALL.md) · [iPhone · iPad · Codespaces](https://codespaces.new/chiuta/PECETE) |
| | [Cod sursă](https://github.com/chiuta/pecete/releases/download/v2.1.0/PECETE-2.1.0-source.zip) · [Sume SHA-256](https://github.com/chiuta/pecete/releases/download/v2.1.0/SHA256SUMS) · [Toate versiunile pe GitHub](https://github.com/chiuta/pecete/releases) · [Ghid de instalare](INSTALL.md) |

Nu există aplicație nativă: PECETE deschide o interfață locală în browser. Încă neîncercat pe un telefon sau Codespace real.

**Varianta Rust:** Nou: varianta Rust, un singur executabil, fără Node.js. Pornești interfața cu „pecete gui”. Aceleași formate de fișiere ca varianta Node.

[Windows x64](https://github.com/chiuta/pecete/releases/download/v2.1.0/pecete-rust-2.1.0-windows-x64.zip) · [macOS Apple Silicon](https://github.com/chiuta/pecete/releases/download/v2.1.0/pecete-rust-2.1.0-macos-arm64.tar.gz) · [macOS Intel](https://github.com/chiuta/pecete/releases/download/v2.1.0/pecete-rust-2.1.0-macos-x64.tar.gz) · [Linux x64](https://github.com/chiuta/pecete/releases/download/v2.1.0/pecete-rust-2.1.0-linux-x64.tar.gz)

> Pachetele nu sunt semnate cu un certificat cumpărat, așa că Windows sau macOS îți pot cere să confirmi prima pornire. Verifică fișierul cu sumele SHA-256 și cu atestarea GitHub.

## Pornește în trei pași

1. Instalează Node.js 24+ și GitHub CLI, apoi rulează gh auth login.
2. Pornește interfața:
   ```
   git clone https://github.com/chiuta/pecete.git && cd pecete && node pecete.mjs gui
   ```
3. Alege aplicațiile și apasă „Instalează semnarea”.

## Sincer despre limite

- Windows SmartScreen și macOS Gatekeeper cer în continuare un certificat de la o autoritate recunoscută. PECETE face fiecare fișier verificabil și îți arată căile gratuite.
- Testat pe magazine și GitHub simulate, încă nu pe conturi reale de magazin. Limitele din plan sunt estimările noastre, nu reguli ale magazinelor.
- Traducerile sunt schițe asistate de calculator. Vorbitorii nativi sunt invitați cu drag să le corecteze.

---

Software liber sub Apache-2.0. Fără urmărire, fără cookie-uri, fără cereri externe. [Apache-2.0](LICENSE) · [INSTALL](INSTALL.md) · [MANUAL](MANUAL.md) · [SECURITY](SECURITY.md)
