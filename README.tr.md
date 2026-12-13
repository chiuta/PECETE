<p align="center"><img src="docs/seal.svg" width="148" alt="PECETE"></p>

# PECETE

**Her sürümü mühürleyin. Reddedilmeden yayımlayın.**

[Română](README.ro.md) · [English](README.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Русский](README.ru.md) · [Български](README.bg.md) · [Српски](README.sr.md) · [Македонски](README.mk.md) · [Polski](README.pl.md) · [Čeština](README.cs.md) · [Slovenčina](README.sk.md) · [Hrvatski](README.hr.md) · [Shqip](README.sq.md) · [Ελληνικά](README.el.md) · [Հայերեն](README.hy.md) · **Türkçe** · [Qırımtatarca](README.crh.md) · [Romani čhib](README.rmy.md) · [Русиньскый язык](README.rue.md) · [ייִדיש](README.yi.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

PECETE, tüm GitHub uygulamalarınızı her işletim sistemi için imzalar, sonra onları temkinli dalgalarla mağazalara taşır. Ücretsiz, yerel ve açık kaynaklı.

**[PECETE'yi edinin](https://github.com/chiuta/pecete/releases/latest)** · [Kılavuzu okuyun](MANUAL.md) · [pecete.chiuta.ro](https://pecete.chiuta.ro/tr/)

## PECETE ne yapar

- **Her yerde imza**. Uygulama başına Ed25519 anahtarları, Android anahtar depoları ve doğrulamalar; kurucuların kendisi tarafından denetlenir.
- **Sizin kalan anahtarlar**. Diskte şifreli, arayüze asla yazılmaz, GitHub'a yalnızca onay adımının ardından gizli anahtar olarak gönderilir.
- **Sel değil, dalgalar**. Günlük sınırlar, gözlem süreleri ve acil durdurma: yüz gönderim istenmeyen posta gibi görünmez.
- **Her mağaza**. Yirmiden fazla mağaza, adım adım kılavuzlar, gönderim paketleri ve kabul edilme olasılığına göre sıralanmış uygulamalar.
- **Sonuçları okur**. Mağazalardaki durumu denetler ve planı kendiliğinden ilerletir; ret sonrası duraklar.
- **Ekran görüntüleri ve 27 dil**. Mağaza boyutlarında ekran görüntüleri, simgeler ve her listenin yerel makine çevirisi.
- **Mağazaların dışında güvenlik ağı**. Obtainium, Scoop, Homebrew, AUR, AltStore, kendi F-Droid deponuz ve kod aynaları.
- **Göndermeden önce kalite**. Riskli ifadeleri ve erişilebilirlik eksiklerini işaretler, gerçek denetiminizden gizlilik politikası yazar.

## Ekran görüntüleri ve 27 dil

[![PECETE](docs/film/pecete-tr.jpg)](docs/film/pecete-tr.mp4)

<p align="center"><img src="docs/shots/gui-03.png" width="49%" alt=""> <img src="docs/shots/gui-09.png" width="49%" alt=""></p>

## PECETE’yi indir

Sisteminizi seçin. Her paket Node.js’i zaten içerir, başka bir şey kurmanız gerekmez.

| | |
|---|---|
| **Windows** | [x64](https://github.com/chiuta/pecete/releases/download/v2.1.0/PECETE-2.1.0-windows-x64.zip) · [ARM64](https://github.com/chiuta/pecete/releases/download/v2.1.0/PECETE-2.1.0-windows-arm64.zip) |
| **macOS** | [Apple Silicon](https://github.com/chiuta/pecete/releases/download/v2.1.0/PECETE-2.1.0-macos-arm64.tar.gz) · [Intel](https://github.com/chiuta/pecete/releases/download/v2.1.0/PECETE-2.1.0-macos-x64.tar.gz) |
| **Linux** | [x64](https://github.com/chiuta/pecete/releases/download/v2.1.0/PECETE-2.1.0-linux-x64.tar.gz) · [ARM64](https://github.com/chiuta/pecete/releases/download/v2.1.0/PECETE-2.1.0-linux-arm64.tar.gz) |
| **Telefon ve tablet** | [Android · Termux](https://github.com/chiuta/pecete/blob/main/INSTALL.md) · [iPhone · iPad · Codespaces](https://codespaces.new/chiuta/PECETE) |
| | [Kaynak kod](https://github.com/chiuta/pecete/releases/download/v2.1.0/PECETE-2.1.0-source.zip) · [SHA-256 toplamları](https://github.com/chiuta/pecete/releases/download/v2.1.0/SHA256SUMS) · [GitHub’daki tüm sürümler](https://github.com/chiuta/pecete/releases) · [Kurulum kılavuzu](INSTALL.md) |

Yerel uygulama yoktur: PECETE tarayıcıda yerel bir arayüz açar. Gerçek bir telefonda veya Codespace’te henüz denenmedi.

**Rust edition:** New: a single-file Rust build, with no Node.js needed. Start the interface with “pecete gui”. Same file formats as the Node edition.

[Windows x64](https://github.com/chiuta/pecete/releases/download/v2.1.0/pecete-rust-2.1.0-windows-x64.zip) · [macOS Apple Silicon](https://github.com/chiuta/pecete/releases/download/v2.1.0/pecete-rust-2.1.0-macos-arm64.tar.gz) · [macOS Intel](https://github.com/chiuta/pecete/releases/download/v2.1.0/pecete-rust-2.1.0-macos-x64.tar.gz) · [Linux x64](https://github.com/chiuta/pecete/releases/download/v2.1.0/pecete-rust-2.1.0-linux-x64.tar.gz)

> Paketler satın alınmış bir sertifikayla imzalanmadığından Windows veya macOS ilk açılışta onay isteyebilir. Dosyayı SHA-256 toplamları ve GitHub doğrulamasıyla denetleyin.

## Üç adımda başlayın

1. Node.js 24+ ve GitHub CLI kurun, sonra gh auth login çalıştırın.
2. Arayüzü başlatın:
   ```
   git clone https://github.com/chiuta/pecete.git && cd pecete && node pecete.mjs gui
   ```
3. Uygulamalarınızı seçin ve “İmzalamayı kur” düğmesine basın.

## Sınırları konusunda dürüst

- Windows SmartScreen ve macOS Gatekeeper hâlâ tanınmış bir kurumdan sertifika ister. PECETE her dosyayı doğrulanabilir kılar ve size ücretsiz yolları gösterir.
- Simüle edilmiş mağazalar ve GitHub ile test edildi, henüz gerçek mağaza hesaplarıyla değil. Plandaki sınırlar bizim tahminlerimizdir, mağaza kuralları değil.
- Çeviriler makine destekli taslaklardır. Ana dili konuşanların düzeltmesini içtenlikle rica ederiz.

---

Apache-2.0 lisanslı özgür yazılım. İzleme yok, çerez yok, dış istek yok. [Apache-2.0](LICENSE) · [INSTALL](INSTALL.md) · [MANUAL](MANUAL.md) · [SECURITY](SECURITY.md)
