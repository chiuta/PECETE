<p align="center"><img src="docs/seal.svg" width="148" alt="PECETE"></p>

# PECETE

**Vulosni çdo version. Publikoni pa u refuzuar.**

[Română](README.ro.md) · [English](README.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Русский](README.ru.md) · [Български](README.bg.md) · [Српски](README.sr.md) · [Македонски](README.mk.md) · [Polski](README.pl.md) · [Čeština](README.cs.md) · [Slovenčina](README.sk.md) · [Hrvatski](README.hr.md) · **Shqip** · [Ελληνικά](README.el.md) · [Հայերեն](README.hy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Romani čhib](README.rmy.md) · [Русиньскый язык](README.rue.md) · [ייִדיש](README.yi.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

PECETE nënshkruan të gjitha aplikacionet tuaja nga GitHub për çdo sistem operativ, pastaj i çon në dyqane me vala të kujdesshme. Falas, lokal dhe me kod të hapur.

**[Merrni PECETE](https://github.com/chiuta/pecete/releases/latest)** · [Lexoni manualin](MANUAL.md) · [pecete.chiuta.ro](https://pecete.chiuta.ro/sq/)

## Çfarë bën PECETE

- **Nënshkrim kudo**. Çelësa Ed25519 për çdo aplikacion, ruajtës çelësash për Android dhe vërtetime, të verifikuara nga vetë instaluesit.
- **Çelësa që mbeten tuajt**. Të enkriptuar në disk, kurrë të shkruar në ndërfaqe, dërgohen në GitHub vetëm si sekrete, pas një hapi miratimi.
- **Vala, jo vërshim**. Kufij ditorë, periudha vëzhgimi dhe ndalim emergjent: njëqind dërgesa nuk duken si mesazhe të padëshiruara.
- **Çdo dyqan**. Mbi njëzet dyqane, udhëzues hap pas hapi, paketa dërgimi dhe aplikacione të renditura sipas shanseve për t’u pranuar.
- **Lexon rezultatet**. Kontrollon gjendjen në dyqane dhe e çon planin përpara vetë, me pauzë pas refuzimeve.
- **Pamje ekrani dhe 27 gjuhë**. Pamje ekrani me përmasat e dyqaneve, ikona dhe përkthim makinerik lokal për çdo faqe.
- **Rrjet sigurie jashtë dyqaneve**. Obtainium, Scoop, Homebrew, AUR, AltStore, depoja juaj F-Droid dhe pasqyra të kodit.
- **Cilësi përpara dërgimit**. Shënon formulime të rrezikshme dhe mangësi aksesueshmërie dhe shkruan politikën e privatësisë nga auditimi juaj real.

## Pamje ekrani dhe 27 gjuhë

[![PECETE](docs/film/pecete-sq.jpg)](docs/film/pecete-sq.mp4)

<p align="center"><img src="docs/shots/gui-03.png" width="49%" alt=""> <img src="docs/shots/gui-09.png" width="49%" alt=""></p>

## Shkarko PECETE

Zgjidh sistemin tënd. Çdo paketë përmban tashmë Node.js, kështu që nuk ka gjë tjetër për të instaluar.

| | |
|---|---|
| **Windows** | [x64](https://github.com/chiuta/pecete/releases/download/v2.1.0/PECETE-2.1.0-windows-x64.zip) · [ARM64](https://github.com/chiuta/pecete/releases/download/v2.1.0/PECETE-2.1.0-windows-arm64.zip) |
| **macOS** | [Apple Silicon](https://github.com/chiuta/pecete/releases/download/v2.1.0/PECETE-2.1.0-macos-arm64.tar.gz) · [Intel](https://github.com/chiuta/pecete/releases/download/v2.1.0/PECETE-2.1.0-macos-x64.tar.gz) |
| **Linux** | [x64](https://github.com/chiuta/pecete/releases/download/v2.1.0/PECETE-2.1.0-linux-x64.tar.gz) · [ARM64](https://github.com/chiuta/pecete/releases/download/v2.1.0/PECETE-2.1.0-linux-arm64.tar.gz) |
| **Telefon dhe tablet** | [Android · Termux](https://github.com/chiuta/pecete/blob/main/INSTALL.md) · [iPhone · iPad · Codespaces](https://codespaces.new/chiuta/PECETE) |
| | [Kodi burimor](https://github.com/chiuta/pecete/releases/download/v2.1.0/PECETE-2.1.0-source.zip) · [Shumat SHA-256](https://github.com/chiuta/pecete/releases/download/v2.1.0/SHA256SUMS) · [Të gjitha botimet në GitHub](https://github.com/chiuta/pecete/releases) · [Udhëzues instalimi](INSTALL.md) |

Nuk ka aplikacion vendas: PECETE hap një ndërfaqe lokale në shfletues. Ende nuk është provuar në telefon ose Codespace të vërtetë.

**Rust edition:** New: a single-file Rust build, with no Node.js needed. Start the interface with “pecete gui”. Same file formats as the Node edition.

[Windows x64](https://github.com/chiuta/pecete/releases/download/v2.1.0/pecete-rust-2.1.0-windows-x64.zip) · [macOS Apple Silicon](https://github.com/chiuta/pecete/releases/download/v2.1.0/pecete-rust-2.1.0-macos-arm64.tar.gz) · [macOS Intel](https://github.com/chiuta/pecete/releases/download/v2.1.0/pecete-rust-2.1.0-macos-x64.tar.gz) · [Linux x64](https://github.com/chiuta/pecete/releases/download/v2.1.0/pecete-rust-2.1.0-linux-x64.tar.gz)

> Paketat nuk janë nënshkruar me certifikatë të blerë, ndaj Windows ose macOS mund të kërkojë konfirmim në nisjen e parë. Kontrolloje skedarin me shumat SHA-256 dhe dëshminë e GitHub.

## Filloni në tre hapa

1. Instaloni Node.js 24+ dhe GitHub CLI, pastaj ekzekutoni gh auth login.
2. Nisni ndërfaqen:
   ```
   git clone https://github.com/chiuta/pecete.git && cd pecete && node pecete.mjs gui
   ```
3. Zgjidhni aplikacionet dhe shtypni «Instalo nënshkrimin».

## I sinqertë për kufijtë

- Windows SmartScreen dhe macOS Gatekeeper kërkojnë ende një certifikatë nga një autoritet i njohur. PECETE e bën çdo skedar të verifikueshëm dhe ju tregon rrugët falas.
- Testuar me dyqane dhe GitHub të simuluar, ende jo me llogari reale dyqanesh. Kufijtë në plan janë vlerësimet tona, jo rregulla të dyqaneve.
- Përkthimet janë skica me ndihmë makine. Folësit amtarë janë të ftuar ngrohtësisht t’i korrigjojnë.

---

Softuer i lirë me licencë Apache-2.0. Pa gjurmim, pa cookies, pa kërkesa të jashtme. [Apache-2.0](LICENSE) · [INSTALL](INSTALL.md) · [MANUAL](MANUAL.md) · [SECURITY](SECURITY.md)
