<p align="center"><img src="docs/seal.svg" width="148" alt="PECETE"></p>

# PECETE

**Sigelu ĉiun version. Eldonu sen esti malakceptita.**

[Română](README.ro.md) · [English](README.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Русский](README.ru.md) · [Български](README.bg.md) · [Српски](README.sr.md) · [Македонски](README.mk.md) · [Polski](README.pl.md) · [Čeština](README.cs.md) · [Slovenčina](README.sk.md) · [Hrvatski](README.hr.md) · [Shqip](README.sq.md) · [Ελληνικά](README.el.md) · [Հայերեն](README.hy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Romani čhib](README.rmy.md) · [Русиньскый язык](README.rue.md) · [ייִדיש](README.yi.md) · **Esperanto** · [Latina](README.la.md)

PECETE subskribas ĉiujn viajn GitHub-aplikaĵojn por ĉiu operaciumo, kaj poste kondukas ilin al la vendejoj per singardaj ondoj. Senpage, loke kaj malfermkode.

**[Akiru PECETE-n](https://github.com/chiuta/pecete/releases/latest)** · [Legu la manlibron](MANUAL.md) · [pecete.chiuta.ro](https://pecete.chiuta.ro/eo/)

## Kion faras PECETE

- **Subskribo ĉie**. Ed25519-ŝlosiloj por ĉiu aplikaĵo, Android-ŝlosilujoj kaj atestoj, kontrolataj de la instalaj programoj mem.
- **Ŝlosiloj, kiuj restas viaj**. Neniam tajpitaj en la interfacon; la privataj subskribaj ŝlosiloj estas sendataj al GitHub kiel ĉifritaj sekretoj.
- **Ondoj, ne inundo**. Tagaj limoj, observaj periodoj kaj krizhaltigo: cent sendoj ne aspektas kiel spamo.
- **Ĉiu vendejo**. Pli ol dudek vendejoj, paŝo-post-paŝaj gvidiloj, senda pakaĵoj kaj aplikaĵoj ordigitaj laŭ la ŝanco de akcepto.
- **Legas la rezultojn**. Kontrolas la staton en la vendejoj kaj mem antaŭenigas vian planon, paŭzante post malakceptoj.
- **Ekrankopioj kaj 27 lingvoj**. Ekrankopioj laŭ la grandoj de la vendejoj, bildsimboloj kaj loka maŝintradukado de ĉiu priskribo.
- **Sekurreto ekster la vendejoj**. Obtainium, Scoop, Homebrew, AUR, AltStore, via propra F-Droid-deponejo kaj kodspegulaĵoj.
- **Kvalito antaŭ la sendo**. Markas riskajn formulojn kaj alirebleco-mankojn kaj verkas privatecan politikon laŭ via reala kontrolo.

## Ekrankopioj kaj 27 lingvoj

[![PECETE](docs/film/pecete-eo.jpg)](docs/film/pecete-eo.mp4)

<p align="center"><img src="docs/shots/gui-03.png" width="49%" alt=""> <img src="docs/shots/gui-09.png" width="49%" alt=""></p>

## Elŝuti PECETE

Elektu vian sistemon. Ĉiu pakaĵo jam enhavas Node.js, do nenio alia instalenda.

| | |
|---|---|
| **Windows** | [x64](https://github.com/chiuta/pecete/releases/download/v2.1.0/PECETE-2.1.0-windows-x64.zip) · [ARM64](https://github.com/chiuta/pecete/releases/download/v2.1.0/PECETE-2.1.0-windows-arm64.zip) |
| **macOS** | [Apple Silicon](https://github.com/chiuta/pecete/releases/download/v2.1.0/PECETE-2.1.0-macos-arm64.tar.gz) · [Intel](https://github.com/chiuta/pecete/releases/download/v2.1.0/PECETE-2.1.0-macos-x64.tar.gz) |
| **Linux** | [x64](https://github.com/chiuta/pecete/releases/download/v2.1.0/PECETE-2.1.0-linux-x64.tar.gz) · [ARM64](https://github.com/chiuta/pecete/releases/download/v2.1.0/PECETE-2.1.0-linux-arm64.tar.gz) |
| **Telefono kaj tabulkomputilo** | [Android · Termux](https://github.com/chiuta/pecete/blob/main/INSTALL.md) · [iPhone · iPad · Codespaces](https://codespaces.new/chiuta/PECETE) |
| | [Fontkodo](https://github.com/chiuta/pecete/releases/download/v2.1.0/PECETE-2.1.0-source.zip) · [SHA-256-sumoj](https://github.com/chiuta/pecete/releases/download/v2.1.0/SHA256SUMS) · [Ĉiuj eldonoj en GitHub](https://github.com/chiuta/pecete/releases) · [Instala gvidilo](INSTALL.md) |

Ne ekzistas denaska aplikaĵo: PECETE malfermas lokan interfacon en la retumilo. Ankoraŭ ne provita en vera telefono aŭ Codespace.

**Rust edition:** New: a single-file Rust build, with no Node.js needed. Start the interface with “pecete gui”. Same file formats as the Node edition.

[Windows x64](https://github.com/chiuta/pecete/releases/download/v2.1.0/pecete-rust-2.1.0-windows-x64.zip) · [macOS Apple Silicon](https://github.com/chiuta/pecete/releases/download/v2.1.0/pecete-rust-2.1.0-macos-arm64.tar.gz) · [macOS Intel](https://github.com/chiuta/pecete/releases/download/v2.1.0/pecete-rust-2.1.0-macos-x64.tar.gz) · [Linux x64](https://github.com/chiuta/pecete/releases/download/v2.1.0/pecete-rust-2.1.0-linux-x64.tar.gz)

> La pakaĵoj ne estas subskribitaj per aĉetita atestilo, do Windows aŭ macOS povas peti konfirmon ĉe la unua lanĉo. Kontrolu la dosieron per la SHA-256-sumoj kaj la GitHub-atesto.

## Komencu per tri paŝoj

1. Instalu Node.js 24+ kaj GitHub CLI, poste rulu gh auth login.
2. Startu la interfacon:
   ```
   git clone https://github.com/chiuta/pecete.git && cd pecete && node pecete.mjs gui
   ```
3. Elektu viajn aplikaĵojn kaj premu «Instali subskribon».

## Honesta pri siaj limoj

- Windows SmartScreen kaj macOS Gatekeeper ankoraŭ postulas atestilon de agnoskita aŭtoritato. PECETE igas ĉiun dosieron kontrolebla kaj montras al vi la senpagajn vojojn.
- Testita kun imititaj vendejoj kaj GitHub, ankoraŭ ne kun realaj vendejaj kontoj. La limoj en la plano estas niaj taksoj, ne reguloj de la vendejoj.
- La tradukoj estas maŝine helpataj skizoj. Denaskaj parolantoj estas varme invitataj korekti ilin.

---

Libera programaro laŭ Apache-2.0. Sen spurado, sen kuketoj, sen eksteraj petoj. [Apache-2.0](LICENSE) · [INSTALL](INSTALL.md) · [MANUAL](MANUAL.md) · [SECURITY](SECURITY.md)
