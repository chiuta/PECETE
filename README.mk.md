<p align="center"><img src="docs/seal.svg" width="148" alt="PECETE"></p>

# PECETE

**Запечатете го секое издание. Објавувајте без одбивање.**

[Română](README.ro.md) · [English](README.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Русский](README.ru.md) · [Български](README.bg.md) · [Српски](README.sr.md) · **Македонски** · [Polski](README.pl.md) · [Čeština](README.cs.md) · [Slovenčina](README.sk.md) · [Hrvatski](README.hr.md) · [Shqip](README.sq.md) · [Ελληνικά](README.el.md) · [Հայերեն](README.hy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Romani čhib](README.rmy.md) · [Русиньскый язык](README.rue.md) · [ייִדיש](README.yi.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

PECETE ги потпишува сите ваши апликации од GitHub за секој оперативен систем, а потоа со претпазливи бранови ги води кон продавниците. Бесплатно, локално и со отворен код.

**[Преземете го PECETE](https://github.com/chiuta/pecete/releases/latest)** · [Прочитајте го прирачникот](MANUAL.md) · [pecete.chiuta.ro](https://pecete.chiuta.ro/mk/)

## Што прави PECETE

- **Потпис насекаде**. Клучеви Ed25519 по апликација, складови на клучеви за Android и атестации што ги проверуваат самите инсталатори.
- **Клучеви што остануваат ваши**. Шифрирани на дискот, никогаш внесени во интерфејсот, се праќаат на GitHub само како тајни, зад чекор на одобрување.
- **Бранови, а не поплава**. Дневни ограничувања, периоди на набљудување и итно запирање: сто испраќања не личат на спам.
- **Сите продавници**. Над дваесет продавници, водичи чекор по чекор, комплети за испраќање и апликации подредени според шансата за прифаќање.
- **Ги чита резултатите**. Ја проверува состојбата во продавниците и сам го придвижува планот, со пауза по одбивањата.
- **Слики од екранот и 27 јазици**. Слики од екранот во големините на продавниците, икони и локален машински превод на секој опис.
- **Заштитна мрежа надвор од продавниците**. Obtainium, Scoop, Homebrew, AUR, AltStore, ваше складиште F-Droid и огледала на кодот.
- **Квалитет пред испраќањето**. Означува ризични формулации и пропусти во пристапноста и пишува политика за приватност според вашата вистинска ревизија.

## Слики од екранот и 27 јазици

[![PECETE](docs/film/pecete-mk.jpg)](docs/film/pecete-mk.mp4)

<p align="center"><img src="docs/shots/gui-03.png" width="49%" alt=""> <img src="docs/shots/gui-09.png" width="49%" alt=""></p>

## Преземете го PECETE

Изберете го вашиот систем. Секој пакет веќе содржи Node.js, па не треба ништо друго да инсталирате.

| | |
|---|---|
| **Windows** | [x64](https://github.com/chiuta/pecete/releases/download/v2.1.0/PECETE-2.1.0-windows-x64.zip) · [ARM64](https://github.com/chiuta/pecete/releases/download/v2.1.0/PECETE-2.1.0-windows-arm64.zip) |
| **macOS** | [Apple Silicon](https://github.com/chiuta/pecete/releases/download/v2.1.0/PECETE-2.1.0-macos-arm64.tar.gz) · [Intel](https://github.com/chiuta/pecete/releases/download/v2.1.0/PECETE-2.1.0-macos-x64.tar.gz) |
| **Linux** | [x64](https://github.com/chiuta/pecete/releases/download/v2.1.0/PECETE-2.1.0-linux-x64.tar.gz) · [ARM64](https://github.com/chiuta/pecete/releases/download/v2.1.0/PECETE-2.1.0-linux-arm64.tar.gz) |
| **Телефон и таблет** | [Android · Termux](https://github.com/chiuta/pecete/blob/main/INSTALL.md) · [iPhone · iPad · Codespaces](https://codespaces.new/chiuta/PECETE) |
| | [Изворен код](https://github.com/chiuta/pecete/releases/download/v2.1.0/PECETE-2.1.0-source.zip) · [SHA-256 збирови](https://github.com/chiuta/pecete/releases/download/v2.1.0/SHA256SUMS) · [Сите изданија на GitHub](https://github.com/chiuta/pecete/releases) · [Упатство за инсталација](INSTALL.md) |

Нема изворна апликација: PECETE отвора локален интерфејс во прелистувачот. Сè уште не е испробано на вистински телефон или Codespace.

**Rust edition:** New: a single-file Rust build, with no Node.js needed. Start the interface with “pecete gui”. Same file formats as the Node edition.

[Windows x64](https://github.com/chiuta/pecete/releases/download/v2.1.0/pecete-rust-2.1.0-windows-x64.zip) · [macOS Apple Silicon](https://github.com/chiuta/pecete/releases/download/v2.1.0/pecete-rust-2.1.0-macos-arm64.tar.gz) · [macOS Intel](https://github.com/chiuta/pecete/releases/download/v2.1.0/pecete-rust-2.1.0-macos-x64.tar.gz) · [Linux x64](https://github.com/chiuta/pecete/releases/download/v2.1.0/pecete-rust-2.1.0-linux-x64.tar.gz)

> Пакетите не се потпишани со купен сертификат, па Windows или macOS може да побараат потврда при првото стартување. Проверете ја датотеката со SHA-256 збировите и атестацијата на GitHub.

## Започнете во три чекори

1. Инсталирајте Node.js 24+ и GitHub CLI, па извршете gh auth login.
2. Стартувајте го интерфејсот:
   ```
   git clone https://github.com/chiuta/pecete.git && cd pecete && node pecete.mjs gui
   ```
3. Изберете апликации и притиснете «Инсталирај потпишување».

## Искрено за ограничувањата

- Windows SmartScreen и macOS Gatekeeper сè уште бараат сертификат од признаена институција. PECETE ја прави секоја датотека проверлива и ви ги покажува бесплатните патишта.
- Тестирано со симулирани продавници и GitHub, сè уште не со вистински сметки во продавници. Ограничувањата во планот се наши проценки, а не правила на продавниците.
- Преводите се нацрти со машинска помош. Мајчините говорители љубезно се поканети да ги поправат.

---

Слободен софтвер под лиценца Apache-2.0. Без следење, без колачиња, без надворешни барања. [Apache-2.0](LICENSE) · [INSTALL](INSTALL.md) · [MANUAL](MANUAL.md) · [SECURITY](SECURITY.md)
