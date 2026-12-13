<p align="center"><img src="docs/seal.svg" width="148" alt="PECETE"></p>

# PECETE

**Zapečatite svako izdanje. Objavljujte bez odbijanja.**

[Română](README.ro.md) · [English](README.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Русский](README.ru.md) · [Български](README.bg.md) · [Српски](README.sr.md) · [Македонски](README.mk.md) · [Polski](README.pl.md) · [Čeština](README.cs.md) · [Slovenčina](README.sk.md) · **Hrvatski** · [Shqip](README.sq.md) · [Ελληνικά](README.el.md) · [Հայերեն](README.hy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Romani čhib](README.rmy.md) · [Русиньскый язык](README.rue.md) · [ייִדיש](README.yi.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

PECETE potpisuje sve vaše aplikacije s GitHuba za svaki operacijski sustav, a zatim ih opreznim valovima vodi u trgovine. Besplatno, lokalno i otvorenog koda.

**[Preuzmite PECETE](https://github.com/chiuta/pecete/releases/latest)** · [Pročitajte priručnik](MANUAL.md) · [pecete.chiuta.ro](https://pecete.chiuta.ro/hr/)

## Što PECETE radi

- **Potpis posvuda**. Ed25519 ključevi po aplikaciji, Androidova spremišta ključeva i atestacije koje provjeravaju sami instalateri.
- **Ključevi koji ostaju vaši**. Šifrirani na disku, nikad upisani u sučelje, na GitHub se šalju samo kao tajne, iza koraka odobrenja.
- **Valovi, a ne poplava**. Dnevna ograničenja, razdoblja promatranja i hitno zaustavljanje: stotinu slanja ne izgleda kao neželjena pošta.
- **Sve trgovine**. Više od dvadeset trgovina, vodiči korak po korak, paketi za slanje i aplikacije poredane prema izgledima za prihvaćanje.
- **Čita rezultate**. Provjerava stanje u trgovinama i sam pomiče vaš plan, uz stanku nakon odbijanja.
- **Snimke zaslona i 27 jezika**. Snimke zaslona u veličinama trgovina, ikone i lokalni strojni prijevod svakog opisa.
- **Sigurnosna mreža izvan trgovina**. Obtainium, Scoop, Homebrew, AUR, AltStore, vaše vlastito F-Droid spremište i zrcala koda.
- **Kvaliteta prije slanja**. Označava rizične formulacije i propuste u pristupačnosti te piše politiku privatnosti prema vašem stvarnom auditu.

## Snimke zaslona i 27 jezika

[![PECETE](docs/film/pecete-hr.jpg)](docs/film/pecete-hr.mp4)

<p align="center"><img src="docs/shots/gui-03.png" width="49%" alt=""> <img src="docs/shots/gui-09.png" width="49%" alt=""></p>

## Preuzmite PECETE

Odaberite svoj sustav. Svaki paket već sadrži Node.js, pa ne treba instalirati ništa drugo.

| | |
|---|---|
| **Windows** | [x64](https://github.com/chiuta/pecete/releases/download/v2.1.0/PECETE-2.1.0-windows-x64.zip) · [ARM64](https://github.com/chiuta/pecete/releases/download/v2.1.0/PECETE-2.1.0-windows-arm64.zip) |
| **macOS** | [Apple Silicon](https://github.com/chiuta/pecete/releases/download/v2.1.0/PECETE-2.1.0-macos-arm64.tar.gz) · [Intel](https://github.com/chiuta/pecete/releases/download/v2.1.0/PECETE-2.1.0-macos-x64.tar.gz) |
| **Linux** | [x64](https://github.com/chiuta/pecete/releases/download/v2.1.0/PECETE-2.1.0-linux-x64.tar.gz) · [ARM64](https://github.com/chiuta/pecete/releases/download/v2.1.0/PECETE-2.1.0-linux-arm64.tar.gz) |
| **Telefon i tablet** | [Android · Termux](https://github.com/chiuta/pecete/blob/main/INSTALL.md) · [iPhone · iPad · Codespaces](https://codespaces.new/chiuta/PECETE) |
| | [Izvorni kod](https://github.com/chiuta/pecete/releases/download/v2.1.0/PECETE-2.1.0-source.zip) · [SHA-256 zbrojevi](https://github.com/chiuta/pecete/releases/download/v2.1.0/SHA256SUMS) · [Sva izdanja na GitHubu](https://github.com/chiuta/pecete/releases) · [Vodič za instalaciju](INSTALL.md) |

Nema izvorne aplikacije: PECETE otvara lokalno sučelje u pregledniku. Još nije isprobano na pravom telefonu ni Codespaceu.

**Rust edition:** New: a single-file Rust build, with no Node.js needed. Start the interface with “pecete gui”. Same file formats as the Node edition.

[Windows x64](https://github.com/chiuta/pecete/releases/download/v2.1.0/pecete-rust-2.1.0-windows-x64.zip) · [macOS Apple Silicon](https://github.com/chiuta/pecete/releases/download/v2.1.0/pecete-rust-2.1.0-macos-arm64.tar.gz) · [macOS Intel](https://github.com/chiuta/pecete/releases/download/v2.1.0/pecete-rust-2.1.0-macos-x64.tar.gz) · [Linux x64](https://github.com/chiuta/pecete/releases/download/v2.1.0/pecete-rust-2.1.0-linux-x64.tar.gz)

> Paketi nisu potpisani kupljenim certifikatom, pa Windows ili macOS mogu tražiti potvrdu pri prvom pokretanju. Provjerite datoteku pomoću SHA-256 zbrojeva i GitHub atestacije.

## Počnite u tri koraka

1. Instalirajte Node.js 24+ i GitHub CLI, zatim pokrenite gh auth login.
2. Pokrenite sučelje:
   ```
   git clone https://github.com/chiuta/pecete.git && cd pecete && node pecete.mjs gui
   ```
3. Odaberite aplikacije i pritisnite „Instaliraj potpisivanje”.

## Iskreno o ograničenjima

- Windows SmartScreen i macOS Gatekeeper i dalje traže certifikat priznatog tijela. PECETE svaku datoteku čini provjerljivom i pokazuje vam besplatne putove.
- Testirano na simuliranim trgovinama i GitHubu, još ne na stvarnim računima trgovina. Ograničenja u planu naše su procjene, a ne pravila trgovina.
- Prijevodi su nacrti uz strojnu pomoć. Izvorne govornike lijepo molimo da ih isprave.

---

Slobodan softver pod licencom Apache-2.0. Bez praćenja, bez kolačića, bez vanjskih zahtjeva. [Apache-2.0](LICENSE) · [INSTALL](INSTALL.md) · [MANUAL](MANUAL.md) · [SECURITY](SECURITY.md)
