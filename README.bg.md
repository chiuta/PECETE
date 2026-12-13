<p align="center"><img src="docs/seal.svg" width="148" alt="PECETE"></p>

# PECETE

**Подпечатайте всяка версия. Публикувайте без отказ.**

[Română](README.ro.md) · [English](README.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Русский](README.ru.md) · **Български** · [Српски](README.sr.md) · [Македонски](README.mk.md) · [Polski](README.pl.md) · [Čeština](README.cs.md) · [Slovenčina](README.sk.md) · [Hrvatski](README.hr.md) · [Shqip](README.sq.md) · [Ελληνικά](README.el.md) · [Հայերեն](README.hy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Romani čhib](README.rmy.md) · [Русиньскый язык](README.rue.md) · [ייִדיש](README.yi.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

PECETE подписва всичките ви приложения от GitHub за всяка операционна система, после ги води към магазините на внимателни вълни. Безплатно, локално и с отворен код.

**[Вземете PECETE](https://github.com/chiuta/pecete/releases/latest)** · [Прочетете ръководството](MANUAL.md) · [pecete.chiuta.ro](https://pecete.chiuta.ro/bg/)

## Какво прави PECETE

- **Подпис навсякъде**. Ключове Ed25519 за всяко приложение, хранилища за ключове на Android и атестации, проверявани от самите инсталатори.
- **Ключове, които остават ваши**. Шифровани на диска, никога не въвеждани в интерфейса, изпращани към GitHub само като тайни след стъпка за одобрение.
- **Вълни, а не порой**. Дневни лимити, периоди на наблюдение и аварийно спиране: сто подавания не приличат на спам.
- **Всички магазини**. Над двадесет магазина, ръководства стъпка по стъпка, комплекти за подаване и приложения, подредени по шанс за одобрение.
- **Чете резултатите**. Проверява състоянието в магазините и сам придвижва плана ви, като спира след откази.
- **Снимки на екрана и 27 езика**. Снимки на екрана с размерите на магазините, икони и локален машинен превод на всяка обява.
- **Предпазна мрежа извън магазините**. Obtainium, Scoop, Homebrew, AUR, AltStore, собствено хранилище F-Droid и огледала на кода.
- **Качество преди подаването**. Отбелязва рискови формулировки и проблеми с достъпността и пише политика за поверителност по вашия реален одит.

## Снимки на екрана и 27 езика

[![PECETE](docs/film/pecete-bg.jpg)](docs/film/pecete-bg.mp4)

<p align="center"><img src="docs/shots/gui-03.png" width="49%" alt=""> <img src="docs/shots/gui-09.png" width="49%" alt=""></p>

## Изтегляне на PECETE

Изберете вашата система. Всеки пакет вече съдържа Node.js, така че няма какво друго да инсталирате.

| | |
|---|---|
| **Windows** | [x64](https://github.com/chiuta/pecete/releases/download/v2.1.0/PECETE-2.1.0-windows-x64.zip) · [ARM64](https://github.com/chiuta/pecete/releases/download/v2.1.0/PECETE-2.1.0-windows-arm64.zip) |
| **macOS** | [Apple Silicon](https://github.com/chiuta/pecete/releases/download/v2.1.0/PECETE-2.1.0-macos-arm64.tar.gz) · [Intel](https://github.com/chiuta/pecete/releases/download/v2.1.0/PECETE-2.1.0-macos-x64.tar.gz) |
| **Linux** | [x64](https://github.com/chiuta/pecete/releases/download/v2.1.0/PECETE-2.1.0-linux-x64.tar.gz) · [ARM64](https://github.com/chiuta/pecete/releases/download/v2.1.0/PECETE-2.1.0-linux-arm64.tar.gz) |
| **Телефон и таблет** | [Android · Termux](https://github.com/chiuta/pecete/blob/main/INSTALL.md) · [iPhone · iPad · Codespaces](https://codespaces.new/chiuta/PECETE) |
| | [Изходен код](https://github.com/chiuta/pecete/releases/download/v2.1.0/PECETE-2.1.0-source.zip) · [Суми SHA-256](https://github.com/chiuta/pecete/releases/download/v2.1.0/SHA256SUMS) · [Всички версии в GitHub](https://github.com/chiuta/pecete/releases) · [Ръководство за инсталиране](INSTALL.md) |

Няма родно приложение: PECETE отваря локален интерфейс в браузъра. Все още не е изпробвано на истински телефон или Codespace.

**Rust edition:** New: a single-file Rust build, with no Node.js needed. Start the interface with “pecete gui”. Same file formats as the Node edition.

[Windows x64](https://github.com/chiuta/pecete/releases/download/v2.1.0/pecete-rust-2.1.0-windows-x64.zip) · [macOS Apple Silicon](https://github.com/chiuta/pecete/releases/download/v2.1.0/pecete-rust-2.1.0-macos-arm64.tar.gz) · [macOS Intel](https://github.com/chiuta/pecete/releases/download/v2.1.0/pecete-rust-2.1.0-macos-x64.tar.gz) · [Linux x64](https://github.com/chiuta/pecete/releases/download/v2.1.0/pecete-rust-2.1.0-linux-x64.tar.gz)

> Пакетите не са подписани с купен сертификат, затова Windows или macOS може да поискат потвърждение при първото стартиране. Проверете файла със сумите SHA-256 и атестацията на GitHub.

## Започнете в три стъпки

1. Инсталирайте Node.js 24+ и GitHub CLI, после изпълнете gh auth login.
2. Стартирайте интерфейса:
   ```
   git clone https://github.com/chiuta/pecete.git && cd pecete && node pecete.mjs gui
   ```
3. Изберете приложенията и натиснете «Инсталирай подписването».

## Честно за ограниченията

- Windows SmartScreen и macOS Gatekeeper все още изискват сертификат от призната институция. PECETE прави всеки файл проверим и ви показва безплатните пътища.
- Тествано със симулирани магазини и GitHub, още не с реални акаунти в магазини. Лимитите в плана са наши оценки, а не правила на магазините.
- Преводите са чернови с машинна помощ. Носителите на езика са сърдечно поканени да ги поправят.

---

Свободен софтуер с лиценз Apache-2.0. Без проследяване, без бисквитки, без външни заявки. [Apache-2.0](LICENSE) · [INSTALL](INSTALL.md) · [MANUAL](MANUAL.md) · [SECURITY](SECURITY.md)
