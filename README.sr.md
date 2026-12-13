<p align="center"><img src="docs/seal.svg" width="148" alt="PECETE"></p>

# PECETE

**Запечатите свако издање. Објављујте без одбијања.**

[Română](README.ro.md) · [English](README.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Русский](README.ru.md) · [Български](README.bg.md) · **Српски** · [Македонски](README.mk.md) · [Polski](README.pl.md) · [Čeština](README.cs.md) · [Slovenčina](README.sk.md) · [Hrvatski](README.hr.md) · [Shqip](README.sq.md) · [Ελληνικά](README.el.md) · [Հայերեն](README.hy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Romani čhib](README.rmy.md) · [Русиньскый язык](README.rue.md) · [ייִדיש](README.yi.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

PECETE потписује све ваше апликације са GitHub-а за сваки оперативни систем, а затим их опрезним таласима води у продавнице. Бесплатно, локално и отвореног кода.

**[Преузмите PECETE](https://github.com/chiuta/pecete/releases/latest)** · [Прочитајте приручник](MANUAL.md) · [pecete.chiuta.ro](https://pecete.chiuta.ro/sr/)

## Шта ради PECETE

- **Потпис свуда**. Ed25519 кључеви по апликацији, Android складишта кључева и атестације које проверавају сами инсталатери.
- **Кључеви који остају ваши**. Шифровани на диску, никад укуцани у интерфејс, на GitHub се шаљу само као тајне, иза корака одобравања.
- **Таласи, а не поплава**. Дневна ограничења, периоди посматрања и хитно заустављање: сто слања не личи на спам.
- **Све продавнице**. Више од двадесет продавница, водичи корак по корак, пакети за слање и апликације поређане по изгледима за прихватање.
- **Чита резултате**. Проверава стање у продавницама и сам помера ваш план, уз паузу након одбијања.
- **Снимци екрана и 27 језика**. Снимци екрана у величинама продавница, иконе и локални машински превод сваког описа.
- **Заштитна мрежа ван продавница**. Obtainium, Scoop, Homebrew, AUR, AltStore, ваше складиште F-Droid и огледала кода.
- **Квалитет пре слања**. Означава ризичне формулације и недостатке приступачности и пише политику приватности према вашој стварној провери.

## Снимци екрана и 27 језика

[![PECETE](docs/film/pecete-sr.jpg)](docs/film/pecete-sr.mp4)

<p align="center"><img src="docs/shots/gui-03.png" width="49%" alt=""> <img src="docs/shots/gui-09.png" width="49%" alt=""></p>

## Преузмите PECETE

Изаберите свој систем. Сваки пакет већ садржи Node.js, па не треба ништа друго да инсталирате.

| | |
|---|---|
| **Windows** | [x64](https://github.com/chiuta/pecete/releases/download/v2.1.0/PECETE-2.1.0-windows-x64.zip) · [ARM64](https://github.com/chiuta/pecete/releases/download/v2.1.0/PECETE-2.1.0-windows-arm64.zip) |
| **macOS** | [Apple Silicon](https://github.com/chiuta/pecete/releases/download/v2.1.0/PECETE-2.1.0-macos-arm64.tar.gz) · [Intel](https://github.com/chiuta/pecete/releases/download/v2.1.0/PECETE-2.1.0-macos-x64.tar.gz) |
| **Linux** | [x64](https://github.com/chiuta/pecete/releases/download/v2.1.0/PECETE-2.1.0-linux-x64.tar.gz) · [ARM64](https://github.com/chiuta/pecete/releases/download/v2.1.0/PECETE-2.1.0-linux-arm64.tar.gz) |
| **Телефон и таблет** | [Android · Termux](https://github.com/chiuta/pecete/blob/main/INSTALL.md) · [iPhone · iPad · Codespaces](https://codespaces.new/chiuta/PECETE) |
| | [Изворни код](https://github.com/chiuta/pecete/releases/download/v2.1.0/PECETE-2.1.0-source.zip) · [SHA-256 суме](https://github.com/chiuta/pecete/releases/download/v2.1.0/SHA256SUMS) · [Сва издања на GitHub-у](https://github.com/chiuta/pecete/releases) · [Водич за инсталацију](INSTALL.md) |

Нема изворне апликације: PECETE отвара локални интерфејс у прегледачу. Још није испробано на правом телефону или Codespace-у.

**Rust edition:** New: a single-file Rust build, with no Node.js needed. Start the interface with “pecete gui”. Same file formats as the Node edition.

[Windows x64](https://github.com/chiuta/pecete/releases/download/v2.1.0/pecete-rust-2.1.0-windows-x64.zip) · [macOS Apple Silicon](https://github.com/chiuta/pecete/releases/download/v2.1.0/pecete-rust-2.1.0-macos-arm64.tar.gz) · [macOS Intel](https://github.com/chiuta/pecete/releases/download/v2.1.0/pecete-rust-2.1.0-macos-x64.tar.gz) · [Linux x64](https://github.com/chiuta/pecete/releases/download/v2.1.0/pecete-rust-2.1.0-linux-x64.tar.gz)

> Пакети нису потписани купљеним сертификатом, па Windows или macOS могу тражити потврду при првом покретању. Проверите датотеку помоћу SHA-256 сума и GitHub атестације.

## Почните у три корака

1. Инсталирајте Node.js 24+ и GitHub CLI, па покрените gh auth login.
2. Покрените интерфејс:
   ```
   git clone https://github.com/chiuta/pecete.git && cd pecete && node pecete.mjs gui
   ```
3. Изаберите апликације и притисните «Инсталирај потписивање».

## Искрено о ограничењима

- Windows SmartScreen и macOS Gatekeeper и даље траже сертификат признатог тела. PECETE сваку датотеку чини проверљивом и показује вам бесплатне путеве.
- Тестирано на симулираним продавницама и GitHub-у, још не на стварним налозима продавница. Ограничења у плану су наше процене, а не правила продавница.
- Преводи су нацрти уз помоћ машине. Изворни говорници су љубазно позвани да их исправе.

---

Слободан софтвер под лиценцом Apache-2.0. Без праћења, без колачића, без спољних захтева. [Apache-2.0](LICENSE) · [INSTALL](INSTALL.md) · [MANUAL](MANUAL.md) · [SECURITY](SECURITY.md)
