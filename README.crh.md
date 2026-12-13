<p align="center"><img src="docs/seal.svg" width="148" alt="PECETE"></p>

# PECETE

**Er sürümni mühürleñiz. Reddetilmeden neşir etiñiz.**

[Română](README.ro.md) · [English](README.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Русский](README.ru.md) · [Български](README.bg.md) · [Српски](README.sr.md) · [Македонски](README.mk.md) · [Polski](README.pl.md) · [Čeština](README.cs.md) · [Slovenčina](README.sk.md) · [Hrvatski](README.hr.md) · [Shqip](README.sq.md) · [Ελληνικά](README.el.md) · [Հայերեն](README.hy.md) · [Türkçe](README.tr.md) · **Qırımtatarca** · [Romani čhib](README.rmy.md) · [Русиньскый язык](README.rue.md) · [ייִדיש](README.yi.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

PECETE bütün GitHub ilovelerinizni er bir operatsion sistema içün imzalay, soñra olarnı ihtiyatlı dalğalarnen mağazalarğa alıp bara. Parasız, mahalliy ve açıq kodlı.

**[PECETE'ni alıñız](https://github.com/chiuta/pecete/releases/latest)** · [Qılavuznı oquñız](MANUAL.md) · [pecete.chiuta.ro](https://pecete.chiuta.ro/crh/)

## PECETE ne yapa

- **Er yerde imza**. Er ilove içün Ed25519 açqıçları, Android açqıç saqlayıcıları ve tasdıqlar; olarnı quruvcılarnıñ ozü teşkere.
- **Sizniki qalğan açqıçlar**. Diskte şifrelengen, interfeysge asla yazılmay, GitHub'qa tek tasdıq adımından soñ sır olaraq yollana.
- **Sel degil, dalğalar**. Kündelik sıñırlar, közetüv devirleri ve acil toqtatuv: yüz yollama spamğa beñzemey.
- **Er mağaza**. Yigirmiden ziyade mağaza, adım-adım qılavuzlar, yollama toplamları ve qabul olunuv ihtimalına köre tizilgen ilovelerle.
- **Netijelerni oqup çıqa**. Mağazalardaki alnı teşkere ve planını ozü ilerletip, red etkeninden soñ toqtap tura.
- **Ekran körünişleri ve 27 til**. Mağaza ölçülerinde ekran körünişleri, işaretler ve er bir yazınıñ mahalliy maşina tercimesi.
- **Mağazalardan tışta emniyet ağı**. Obtainium, Scoop, Homebrew, AUR, AltStore, öz F-Droid deposıñız ve kod ayna nusqaları.
- **Yollamazdan evel sıfat**. Tehlikeli ifadelerni ve eriştirilebilirlik eksiklerini körsete, hakiqiy teşkeriviñizden gizlilik siyasetini yaza.

## Ekran körünişleri ve 27 til

[![PECETE](docs/film/pecete-crh.jpg)](docs/film/pecete-crh.mp4)

<p align="center"><img src="docs/shots/gui-03.png" width="49%" alt=""> <img src="docs/shots/gui-09.png" width="49%" alt=""></p>

## PECETE’ni yükle

Sistemñizni sayñız. Er paket Node.js’ni içine ala, başqa bir şey kurmağa kerek yoq.

| | |
|---|---|
| **Windows** | [x64](https://github.com/chiuta/pecete/releases/download/v2.1.0/PECETE-2.1.0-windows-x64.zip) · [ARM64](https://github.com/chiuta/pecete/releases/download/v2.1.0/PECETE-2.1.0-windows-arm64.zip) |
| **macOS** | [Apple Silicon](https://github.com/chiuta/pecete/releases/download/v2.1.0/PECETE-2.1.0-macos-arm64.tar.gz) · [Intel](https://github.com/chiuta/pecete/releases/download/v2.1.0/PECETE-2.1.0-macos-x64.tar.gz) |
| **Linux** | [x64](https://github.com/chiuta/pecete/releases/download/v2.1.0/PECETE-2.1.0-linux-x64.tar.gz) · [ARM64](https://github.com/chiuta/pecete/releases/download/v2.1.0/PECETE-2.1.0-linux-arm64.tar.gz) |
| **Telefon ve tablet** | [Android · Termux](https://github.com/chiuta/pecete/blob/main/INSTALL.md) · [iPhone · iPad · Codespaces](https://codespaces.new/chiuta/PECETE) |
| | [Menba kodu](https://github.com/chiuta/pecete/releases/download/v2.1.0/PECETE-2.1.0-source.zip) · [SHA-256 summaları](https://github.com/chiuta/pecete/releases/download/v2.1.0/SHA256SUMS) · [GitHub’taki barça neşirler](https://github.com/chiuta/pecete/releases) · [Kurulış rehberi](INSTALL.md) |

Yerli ilâve yoq: PECETE brauzerde mahalliy arayüz aça. Aqiqiy telefonda yaki Codespace’te daa sınalmağan.

**Rust edition:** New: a single-file Rust build, with no Node.js needed. Start the interface with “pecete gui”. Same file formats as the Node edition.

[Windows x64](https://github.com/chiuta/pecete/releases/download/v2.1.0/pecete-rust-2.1.0-windows-x64.zip) · [macOS Apple Silicon](https://github.com/chiuta/pecete/releases/download/v2.1.0/pecete-rust-2.1.0-macos-arm64.tar.gz) · [macOS Intel](https://github.com/chiuta/pecete/releases/download/v2.1.0/pecete-rust-2.1.0-macos-x64.tar.gz) · [Linux x64](https://github.com/chiuta/pecete/releases/download/v2.1.0/pecete-rust-2.1.0-linux-x64.tar.gz)

> Paketler satın alınğan şahadetname ile imzalanmağan, şuña körä Windows yaki macOS ilk açılışta tasdıq isteyip bile. Dosyanı SHA-256 summaları ve GitHub tasdığı ile teşkeriñiz.

## Üç adımda başlañız

1. Node.js 24+ ve GitHub CLI quruñız, soñra gh auth login çalıştırıñız.
2. Interfeysni başlatıñız:
   ```
   git clone https://github.com/chiuta/pecete.git && cd pecete && node pecete.mjs gui
   ```
3. İlovelerni saylañız ve “İmzalamanı qur” düymesine basıñız.

## Sıñırları aqqında samimiy

- Windows SmartScreen ve macOS Gatekeeper evelki kibi tanılğan idareniñ sertifikatını istey. PECETE er faylnı teşkerilir eter ve parasız yollarnı kösterir.
- Taqlit etilgen mağazalar ve GitHub'nen sınaldı, ela de aqiqiy mağaza hesapları ile degil. Plandaki sıñırlar bizim tahminlerimizdir, mağaza qaideleri degil.
- Tercimeler maşina yardımınen yazılğan taslaqlardır. Ana tilini bilgenlerni tüzetmege yürekten davet etemiz.

---

Apache-2.0 ruhsatlı serbest yazılım. Közetüv yoq, cookie yoq, tışqı talap yoq. [Apache-2.0](LICENSE) · [INSTALL](INSTALL.md) · [MANUAL](MANUAL.md) · [SECURITY](SECURITY.md)
