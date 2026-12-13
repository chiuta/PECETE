<p align="center"><img src="docs/seal.svg" width="148" alt="PECETE"></p>

# PECETE

**Thov o pečato pe sakoi verzija. Publikin bi te na pelo.**

[Română](README.ro.md) · [English](README.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Русский](README.ru.md) · [Български](README.bg.md) · [Српски](README.sr.md) · [Македонски](README.mk.md) · [Polski](README.pl.md) · [Čeština](README.cs.md) · [Slovenčina](README.sk.md) · [Hrvatski](README.hr.md) · [Shqip](README.sq.md) · [Ελληνικά](README.el.md) · [Հայերեն](README.hy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · **Romani čhib** · [Русиньскый язык](README.rue.md) · [ייִדיש](README.yi.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

O PECETE semninel savore tire aplikaciji andar o GitHub vaś sako operativno sistemo, pale len andi dukjanja pe sigurne valuri. Bi love, lokalno thaj putardo kodo.

**[Le o PECETE](https://github.com/chiuta/pecete/releases/latest)** · [Genin o manuali](MANUAL.md) · [pecete.chiuta.ro](https://pecete.chiuta.ro/rmy/)

## So kerel o PECETE

- **Semnaturo sakothe**. Ed25519 chavi vaś sako aplikacija, Android keystore thaj atestaciji, so dikhen len o instalatora korkoro.
- **Chavi so ačhon tire**. Šifrime pe disko, na čhivde ando interfejso, bičhaldi ko GitHub numa sar sekreti, palal jekh hapi vaś aprobacija.
- **Valuri, na paj**. Limiti sako dives, vaxt vaś dikhipen thaj stopo ando nasul: šel bičhaldipe na dikhen sar spam.
- **Sako dukjan**. Buteder sar biš dukjana, ghidi hapi hapi, kitovi vaś bičhaldipe thaj aplikaciji rendime pale šansa te len len.
- **Genel o rezultati**. Dikhel e situacija andi dukjana thaj tromal o plano korkoro, ačhel pale e refuzuri.
- **Screenshotura thaj 27 chhiba**. Screenshotura ando mištipe e dukjanengo, ikoni thaj lokalno mašinako rromipen vaś sako listing.
- **Sigurimasko jalo avri e dukjanendar**. Obtainium, Scoop, Homebrew, AUR, AltStore, tiro F-Droid depozito thaj ogliji e kodosko.
- **Kvaliteta angla te bičhalel**. Sikavel riskosa lava thaj kanklipen pe accessibilitate thaj ramol politika e privatimasko andar o čačo audit.

## Screenshotura thaj 27 chhiba

[![PECETE](docs/film/pecete-rmy.jpg)](docs/film/pecete-rmy.mp4)

<p align="center"><img src="docs/shots/gui-03.png" width="49%" alt=""> <img src="docs/shots/gui-09.png" width="49%" alt=""></p>

## Zlav o PECETE

Ister o sistema. Sako paketo si les dži o Node.js, ni si so aver te instalines.

| | |
|---|---|
| **Windows** | [x64](https://github.com/chiuta/pecete/releases/download/v2.1.0/PECETE-2.1.0-windows-x64.zip) · [ARM64](https://github.com/chiuta/pecete/releases/download/v2.1.0/PECETE-2.1.0-windows-arm64.zip) |
| **macOS** | [Apple Silicon](https://github.com/chiuta/pecete/releases/download/v2.1.0/PECETE-2.1.0-macos-arm64.tar.gz) · [Intel](https://github.com/chiuta/pecete/releases/download/v2.1.0/PECETE-2.1.0-macos-x64.tar.gz) |
| **Linux** | [x64](https://github.com/chiuta/pecete/releases/download/v2.1.0/PECETE-2.1.0-linux-x64.tar.gz) · [ARM64](https://github.com/chiuta/pecete/releases/download/v2.1.0/PECETE-2.1.0-linux-arm64.tar.gz) |
| **Telefono thaj tableto** | [Android · Termux](https://github.com/chiuta/pecete/blob/main/INSTALL.md) · [iPhone · iPad · Codespaces](https://codespaces.new/chiuta/PECETE) |
| | [Kodo kotar iril](https://github.com/chiuta/pecete/releases/download/v2.1.0/PECETE-2.1.0-source.zip) · [SHA-256 sume](https://github.com/chiuta/pecete/releases/download/v2.1.0/SHA256SUMS) · [Sa e verzije pe GitHub](https://github.com/chiuta/pecete/releases) · [Vodičo vaš instalacija](INSTALL.md) |

Naj nativno aplikacija: o PECETE phravel lokalno interfejso ando brauzeri. Ni sas probirime pe čačuno telefono vaj Codespace.

**Rust edition:** New: a single-file Rust build, with no Node.js needed. Start the interface with “pecete gui”. Same file formats as the Node edition.

[Windows x64](https://github.com/chiuta/pecete/releases/download/v2.1.0/pecete-rust-2.1.0-windows-x64.zip) · [macOS Apple Silicon](https://github.com/chiuta/pecete/releases/download/v2.1.0/pecete-rust-2.1.0-macos-arm64.tar.gz) · [macOS Intel](https://github.com/chiuta/pecete/releases/download/v2.1.0/pecete-rust-2.1.0-macos-x64.tar.gz) · [Linux x64](https://github.com/chiuta/pecete/releases/download/v2.1.0/pecete-rust-2.1.0-linux-x64.tar.gz)

> O paketi naj thodine e kinde certifikatosa, vaš kodi o Windows vaj o macOS šaj mangel te anes pe lav o prvo startišagi. Dikh o fajlo e SHA-256 sumenca thaj e GitHub atestacijasa.

## Cher ando trin hapi

1. Instalin Node.js 24+ thaj GitHub CLI, pale kher gh auth login.
2. Starti o interfejso:
   ```
   git clone https://github.com/chiuta/pecete.git && cd pecete && node pecete.mjs gui
   ```
3. Alosar e aplikaciji thaj pelo pe «Instalin e semnatura».

## Čačipnaskero pal o limiti

- Windows SmartScreen thaj macOS Gatekeeper mangen ka certifikato katar jekh autoriteto. O PECETE kerel sako fajlo te vazdel te dikhel pe, thaj sikavel tut e bi-lovengere droma.
- Probime pe simulime dukjana thaj GitHub, ma ni pe čače konturi. E limiti ando plano si amare vazdipena, na regulile e dukjanengere.
- E rromipena si taslake mašinasa. E manusha so vorbin e chhib sar dej thaj dad si vazdime te thovel len mištes.

---

Slobodno softveri tala Apache-2.0. Bi dikhipen, bi cookies, bi avrutne rodipena. [Apache-2.0](LICENSE) · [INSTALL](INSTALL.md) · [MANUAL](MANUAL.md) · [SECURITY](SECURITY.md)
