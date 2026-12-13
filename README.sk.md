<p align="center"><img src="docs/seal.svg" width="148" alt="PECETE"></p>

# PECETE

**Zapečaťte každé vydanie. Publikujte bez odmietnutia.**

[Română](README.ro.md) · [English](README.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Русский](README.ru.md) · [Български](README.bg.md) · [Српски](README.sr.md) · [Македонски](README.mk.md) · [Polski](README.pl.md) · [Čeština](README.cs.md) · **Slovenčina** · [Hrvatski](README.hr.md) · [Shqip](README.sq.md) · [Ελληνικά](README.el.md) · [Հայերեն](README.hy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Romani čhib](README.rmy.md) · [Русиньскый язык](README.rue.md) · [ייִדיש](README.yi.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

PECETE podpíše všetky vaše aplikácie z GitHubu pre každý operačný systém a potom ich opatrnými vlnami zavedie do obchodov. Zadarmo, lokálne a s otvoreným kódom.

**[Získať PECETE](https://github.com/chiuta/pecete/releases/latest)** · [Prečítať príručku](MANUAL.md) · [pecete.chiuta.ro](https://pecete.chiuta.ro/sk/)

## Čo PECETE robí

- **Podpis všade**. Kľúče Ed25519 pre každú aplikáciu, úložiská kľúčov Androidu a atestácie, ktoré overujú samotné inštalátory.
- **Kľúče, ktoré zostávajú vaše**. Šifrované na disku, nikdy nezadávané do rozhrania, na GitHub odosielané len ako tajomstvá za schvaľovacím krokom.
- **Vlny, nie potopa**. Denné limity, obdobia pozorovania a núdzové zastavenie: sto odoslaní nevyzerá ako spam.
- **Každý obchod**. Vyše dvadsať obchodov, sprievodcovia krok za krokom, súpravy na odoslanie a aplikácie zoradené podľa šance na schválenie.
- **Číta výsledky**. Kontroluje stav v obchodoch a plán posúva sám, po zamietnutiach s pauzou.
- **Snímky obrazovky a 27 jazykov**. Snímky obrazovky vo veľkostiach obchodov, ikony a lokálny strojový preklad každej karty.
- **Záchranná sieť mimo obchodov**. Obtainium, Scoop, Homebrew, AUR, AltStore, vlastný repozitár F-Droid a zrkadlá kódu.
- **Kvalita pred odoslaním**. Označí rizikové formulácie a medzery v prístupnosti a napíše zásady ochrany osobných údajov podľa vášho skutočného auditu.

## Snímky obrazovky a 27 jazykov

[![PECETE](docs/film/pecete-sk.jpg)](docs/film/pecete-sk.mp4)

<p align="center"><img src="docs/shots/gui-03.png" width="49%" alt=""> <img src="docs/shots/gui-09.png" width="49%" alt=""></p>

## Stiahnuť PECETE

Vyberte svoj systém. Každý balík už obsahuje Node.js, takže netreba inštalovať nič ďalšie.

| | |
|---|---|
| **Windows** | [x64](https://github.com/chiuta/pecete/releases/download/v2.1.0/PECETE-2.1.0-windows-x64.zip) · [ARM64](https://github.com/chiuta/pecete/releases/download/v2.1.0/PECETE-2.1.0-windows-arm64.zip) |
| **macOS** | [Apple Silicon](https://github.com/chiuta/pecete/releases/download/v2.1.0/PECETE-2.1.0-macos-arm64.tar.gz) · [Intel](https://github.com/chiuta/pecete/releases/download/v2.1.0/PECETE-2.1.0-macos-x64.tar.gz) |
| **Linux** | [x64](https://github.com/chiuta/pecete/releases/download/v2.1.0/PECETE-2.1.0-linux-x64.tar.gz) · [ARM64](https://github.com/chiuta/pecete/releases/download/v2.1.0/PECETE-2.1.0-linux-arm64.tar.gz) |
| **Telefón a tablet** | [Android · Termux](https://github.com/chiuta/pecete/blob/main/INSTALL.md) · [iPhone · iPad · Codespaces](https://codespaces.new/chiuta/PECETE) |
| | [Zdrojový kód](https://github.com/chiuta/pecete/releases/download/v2.1.0/PECETE-2.1.0-source.zip) · [Súčty SHA-256](https://github.com/chiuta/pecete/releases/download/v2.1.0/SHA256SUMS) · [Všetky vydania na GitHube](https://github.com/chiuta/pecete/releases) · [Návod na inštaláciu](INSTALL.md) |

Natívna aplikácia neexistuje: PECETE otvorí lokálne rozhranie v prehliadači. Zatiaľ nevyskúšané na skutočnom telefóne ani Codespace.

**Rust edition:** New: a single-file Rust build, with no Node.js needed. Start the interface with “pecete gui”. Same file formats as the Node edition.

[Windows x64](https://github.com/chiuta/pecete/releases/download/v2.1.0/pecete-rust-2.1.0-windows-x64.zip) · [macOS Apple Silicon](https://github.com/chiuta/pecete/releases/download/v2.1.0/pecete-rust-2.1.0-macos-arm64.tar.gz) · [macOS Intel](https://github.com/chiuta/pecete/releases/download/v2.1.0/pecete-rust-2.1.0-macos-x64.tar.gz) · [Linux x64](https://github.com/chiuta/pecete/releases/download/v2.1.0/pecete-rust-2.1.0-linux-x64.tar.gz)

> Balíky nie sú podpísané zakúpeným certifikátom, preto môže Windows alebo macOS pri prvom spustení žiadať potvrdenie. Súbor overte pomocou súčtov SHA-256 a atestácie GitHub.

## Začnite v troch krokoch

1. Nainštalujte Node.js 24+ a GitHub CLI, potom spustite gh auth login.
2. Spustite rozhranie:
   ```
   git clone https://github.com/chiuta/pecete.git && cd pecete && node pecete.mjs gui
   ```
3. Vyberte aplikácie a stlačte „Nainštalovať podpisovanie“.

## Úprimne o obmedzeniach

- Windows SmartScreen a macOS Gatekeeper stále vyžadujú certifikát uznanej autority. PECETE robí každý súbor overiteľným a ukáže vám bezplatné cesty.
- Testované na simulovaných obchodoch a GitHube, zatiaľ nie na skutočných účtoch obchodov. Limity v pláne sú naše odhady, nie pravidlá obchodov.
- Preklady sú koncepty s pomocou stroja. Rodených hovorcov srdečne prosíme o opravy.

---

Slobodný softvér s licenciou Apache-2.0. Bez sledovania, bez cookies, bez externých požiadaviek. [Apache-2.0](LICENSE) · [INSTALL](INSTALL.md) · [MANUAL](MANUAL.md) · [SECURITY](SECURITY.md)
