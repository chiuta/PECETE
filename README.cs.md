<p align="center"><img src="docs/seal.svg" width="148" alt="PECETE"></p>

# PECETE

**Zpečeťte každé vydání. Publikujte bez odmítnutí.**

[Română](README.ro.md) · [English](README.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Русский](README.ru.md) · [Български](README.bg.md) · [Српски](README.sr.md) · [Македонски](README.mk.md) · [Polski](README.pl.md) · **Čeština** · [Slovenčina](README.sk.md) · [Hrvatski](README.hr.md) · [Shqip](README.sq.md) · [Ελληνικά](README.el.md) · [Հայերեն](README.hy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Romani čhib](README.rmy.md) · [Русиньскый язык](README.rue.md) · [ייִדיש](README.yi.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

PECETE podepíše všechny vaše aplikace z GitHubu pro každý operační systém a pak je opatrnými vlnami zavede do obchodů. Zdarma, lokálně a s otevřeným kódem.

**[Získat PECETE](https://github.com/chiuta/pecete/releases/latest)** · [Přečíst příručku](MANUAL.md) · [pecete.chiuta.ro](https://pecete.chiuta.ro/cs/)

## Co PECETE dělá

- **Podpis všude**. Klíče Ed25519 pro každou aplikaci, úložiště klíčů Androidu a atestace, které ověřují samotné instalátory.
- **Klíče, které zůstávají vaše**. Šifrované na disku, nikdy nezadávané do rozhraní, na GitHub odesílané jen jako tajemství za schvalovacím krokem.
- **Vlny, ne potopa**. Denní limity, doby pozorování a nouzové zastavení: sto odeslání nevypadá jako spam.
- **Každý obchod**. Přes dvacet obchodů, průvodci krok za krokem, sady pro odeslání a aplikace seřazené podle šance na schválení.
- **Čte výsledky**. Kontroluje stav v obchodech a plán posouvá sám, po zamítnutích s pauzou.
- **Snímky obrazovky a 27 jazyků**. Snímky obrazovky ve velikostech obchodů, ikony a místní strojový překlad každé karty.
- **Záchranná síť mimo obchody**. Obtainium, Scoop, Homebrew, AUR, AltStore, vlastní repozitář F-Droid a zrcadla kódu.
- **Kvalita před odesláním**. Označí rizikové formulace a mezery v přístupnosti a napíše zásady ochrany soukromí podle vašeho skutečného auditu.

## Snímky obrazovky a 27 jazyků

[![PECETE](docs/film/pecete-cs.jpg)](docs/film/pecete-cs.mp4)

<p align="center"><img src="docs/shots/gui-03.png" width="49%" alt=""> <img src="docs/shots/gui-09.png" width="49%" alt=""></p>

## Stáhnout PECETE

Vyberte svůj systém. Každý balíček už obsahuje Node.js, takže nic dalšího instalovat nemusíte.

| | |
|---|---|
| **Windows** | [x64](https://github.com/chiuta/pecete/releases/download/v2.1.0/PECETE-2.1.0-windows-x64.zip) · [ARM64](https://github.com/chiuta/pecete/releases/download/v2.1.0/PECETE-2.1.0-windows-arm64.zip) |
| **macOS** | [Apple Silicon](https://github.com/chiuta/pecete/releases/download/v2.1.0/PECETE-2.1.0-macos-arm64.tar.gz) · [Intel](https://github.com/chiuta/pecete/releases/download/v2.1.0/PECETE-2.1.0-macos-x64.tar.gz) |
| **Linux** | [x64](https://github.com/chiuta/pecete/releases/download/v2.1.0/PECETE-2.1.0-linux-x64.tar.gz) · [ARM64](https://github.com/chiuta/pecete/releases/download/v2.1.0/PECETE-2.1.0-linux-arm64.tar.gz) |
| **Telefon a tablet** | [Android · Termux](https://github.com/chiuta/pecete/blob/main/INSTALL.md) · [iPhone · iPad · Codespaces](https://codespaces.new/chiuta/PECETE) |
| | [Zdrojový kód](https://github.com/chiuta/pecete/releases/download/v2.1.0/PECETE-2.1.0-source.zip) · [Součty SHA-256](https://github.com/chiuta/pecete/releases/download/v2.1.0/SHA256SUMS) · [Všechna vydání na GitHubu](https://github.com/chiuta/pecete/releases) · [Návod k instalaci](INSTALL.md) |

Nativní aplikace neexistuje: PECETE otevře místní rozhraní v prohlížeči. Zatím nevyzkoušeno na skutečném telefonu ani Codespace.

**Rust edition:** New: a single-file Rust build, with no Node.js needed. Start the interface with “pecete gui”. Same file formats as the Node edition.

[Windows x64](https://github.com/chiuta/pecete/releases/download/v2.1.0/pecete-rust-2.1.0-windows-x64.zip) · [macOS Apple Silicon](https://github.com/chiuta/pecete/releases/download/v2.1.0/pecete-rust-2.1.0-macos-arm64.tar.gz) · [macOS Intel](https://github.com/chiuta/pecete/releases/download/v2.1.0/pecete-rust-2.1.0-macos-x64.tar.gz) · [Linux x64](https://github.com/chiuta/pecete/releases/download/v2.1.0/pecete-rust-2.1.0-linux-x64.tar.gz)

> Balíčky nejsou podepsány zakoupeným certifikátem, proto může Windows nebo macOS při prvním spuštění žádat o potvrzení. Soubor ověřte pomocí součtů SHA-256 a atestace GitHub.

## Začněte ve třech krocích

1. Nainstalujte Node.js 24+ a GitHub CLI, pak spusťte gh auth login.
2. Spusťte rozhraní:
   ```
   git clone https://github.com/chiuta/pecete.git && cd pecete && node pecete.mjs gui
   ```
3. Vyberte aplikace a stiskněte „Nainstalovat podepisování“.

## Upřímně o omezeních

- Windows SmartScreen a macOS Gatekeeper stále vyžadují certifikát uznané autority. PECETE činí každý soubor ověřitelným a ukáže vám bezplatné cesty.
- Testováno na simulovaných obchodech a GitHubu, zatím ne na skutečných účtech obchodů. Limity v plánu jsou naše odhady, ne pravidla obchodů.
- Překlady jsou koncepty s pomocí stroje. Rodilé mluvčí srdečně prosíme o opravy.

---

Svobodný software pod licencí Apache-2.0. Bez sledování, bez cookies, bez externích požadavků. [Apache-2.0](LICENSE) · [INSTALL](INSTALL.md) · [MANUAL](MANUAL.md) · [SECURITY](SECURITY.md)
