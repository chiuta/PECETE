<p align="center"><img src="docs/seal.svg" width="148" alt="PECETE"></p>

# PECETE

**Pecsételj le minden kiadást. Tedd közzé elutasítás nélkül.**

[Română](README.ro.md) · [English](README.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · **Magyar** · [Українська](README.uk.md) · [Русский](README.ru.md) · [Български](README.bg.md) · [Српски](README.sr.md) · [Македонски](README.mk.md) · [Polski](README.pl.md) · [Čeština](README.cs.md) · [Slovenčina](README.sk.md) · [Hrvatski](README.hr.md) · [Shqip](README.sq.md) · [Ελληνικά](README.el.md) · [Հայերեն](README.hy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Romani čhib](README.rmy.md) · [Русиньскый язык](README.rue.md) · [ייִדיש](README.yi.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

A PECETE minden GitHub-alkalmazásodat aláírja minden operációs rendszerre, majd óvatos hullámokban viszi az áruházakba. Ingyenes, helyi és nyílt forráskódú.

**[PECETE letöltése](https://github.com/chiuta/pecete/releases/latest)** · [A kézikönyv elolvasása](MANUAL.md) · [pecete.chiuta.ro](https://pecete.chiuta.ro/hu/)

## Mit csinál a PECETE

- **Aláírás mindenhol**. Alkalmazásonkénti Ed25519-kulcsok, Android-keystore-ok és tanúsítások, amelyeket maguk a telepítők ellenőriznek.
- **Kulcsok, amelyek a tieid maradnak**. Lemezen titkosítva, a felületbe sosem begépelve, csak jóváhagyási lépés mögött, titokként küldve a GitHubra.
- **Hullámok, nem áradat**. Napi korlátok, megfigyelési időszakok és vészleállító: száz beküldés nem hat kéretlen levélnek.
- **Minden áruház**. Húsznál több áruház, lépésenkénti útmutatókkal, beküldési csomagokkal és az elfogadás esélye szerint rendezett alkalmazásokkal.
- **Olvassa az eredményeket**. Ellenőrzi az áruházak állapotát, és magától halad a tervvel, elutasítások után szünetet tartva.
- **Képernyőképek és 27 nyelv**. Áruházméretű képernyőképek, ikonok és minden adatlap helyi gépi fordítása.
- **Biztonsági háló az áruházakon kívül**. Obtainium, Scoop, Homebrew, AUR, AltStore, saját F-Droid-tár és kódtükrök.
- **Minőség a beküldés előtt**. Jelzi a kockázatos megfogalmazásokat és a hozzáférhetőségi hiányokat, és a valódi auditod alapján adatvédelmi tájékoztatót ír.

## Képernyőképek és 27 nyelv

[![PECETE](docs/film/pecete-hu.jpg)](docs/film/pecete-hu.mp4)

<p align="center"><img src="docs/shots/gui-03.png" width="49%" alt=""> <img src="docs/shots/gui-09.png" width="49%" alt=""></p>

## A PECETE letöltése

Válaszd ki a rendszeredet. Minden csomag tartalmazza a Node.js-t, nincs mit másat telepíteni.

| | |
|---|---|
| **Windows** | [x64](https://github.com/chiuta/pecete/releases/download/v2.1.0/PECETE-2.1.0-windows-x64.zip) · [ARM64](https://github.com/chiuta/pecete/releases/download/v2.1.0/PECETE-2.1.0-windows-arm64.zip) |
| **macOS** | [Apple Silicon](https://github.com/chiuta/pecete/releases/download/v2.1.0/PECETE-2.1.0-macos-arm64.tar.gz) · [Intel](https://github.com/chiuta/pecete/releases/download/v2.1.0/PECETE-2.1.0-macos-x64.tar.gz) |
| **Linux** | [x64](https://github.com/chiuta/pecete/releases/download/v2.1.0/PECETE-2.1.0-linux-x64.tar.gz) · [ARM64](https://github.com/chiuta/pecete/releases/download/v2.1.0/PECETE-2.1.0-linux-arm64.tar.gz) |
| **Telefon és tablet** | [Android · Termux](https://github.com/chiuta/pecete/blob/main/INSTALL.md) · [iPhone · iPad · Codespaces](https://codespaces.new/chiuta/PECETE) |
| | [Forráskód](https://github.com/chiuta/pecete/releases/download/v2.1.0/PECETE-2.1.0-source.zip) · [SHA-256 összegek](https://github.com/chiuta/pecete/releases/download/v2.1.0/SHA256SUMS) · [Minden kiadás a GitHubon](https://github.com/chiuta/pecete/releases) · [Telepítési útmutató](INSTALL.md) |

Nincs natív alkalmazás: a PECETE helyi felületet nyit a böngészőben. Valódi telefonon vagy Codespace-en még nem próbáltuk ki.

**Rust edition:** New: a single-file Rust build, with no Node.js needed. Start the interface with “pecete gui”. Same file formats as the Node edition.

[Windows x64](https://github.com/chiuta/pecete/releases/download/v2.1.0/pecete-rust-2.1.0-windows-x64.zip) · [macOS Apple Silicon](https://github.com/chiuta/pecete/releases/download/v2.1.0/pecete-rust-2.1.0-macos-arm64.tar.gz) · [macOS Intel](https://github.com/chiuta/pecete/releases/download/v2.1.0/pecete-rust-2.1.0-macos-x64.tar.gz) · [Linux x64](https://github.com/chiuta/pecete/releases/download/v2.1.0/pecete-rust-2.1.0-linux-x64.tar.gz)

> A csomagok nincsenek megvásárolt tanúsítvánnyal aláírva, ezért a Windows vagy a macOS kérheti az első indítás megerősítését. Ellenőrizd a fájlt az SHA-256 összegekkel és a GitHub-tanúsítvánnyal.

## Indulás három lépésben

1. Telepítsd a Node.js 24+ és a GitHub CLI eszközt, majd futtasd: gh auth login.
2. Indítsd el a felületet:
   ```
   git clone https://github.com/chiuta/pecete.git && cd pecete && node pecete.mjs gui
   ```
3. Válaszd ki az alkalmazásokat, és nyomd meg az „Aláírás telepítése” gombot.

## Őszinte a korlátairól

- A Windows SmartScreen és a macOS Gatekeeper továbbra is elismert hatóság tanúsítványát várja. A PECETE minden fájlt ellenőrizhetővé tesz, és megmutatja az ingyenes utakat.
- Szimulált áruházakkal és GitHubbal tesztelve, valódi áruházi fiókokkal még nem. A tervben szereplő korlátok a mi becsléseink, nem áruházi szabályok.
- A fordítások gépi segítséggel készült vázlatok. Az anyanyelvi beszélőket szeretettel kérjük a javításukra.

---

Szabad szoftver Apache-2.0 licenccel. Nincs követés, nincs süti, nincs külső kérés. [Apache-2.0](LICENSE) · [INSTALL](INSTALL.md) · [MANUAL](MANUAL.md) · [SECURITY](SECURITY.md)
