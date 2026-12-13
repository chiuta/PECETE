<p align="center"><img src="docs/seal.svg" width="148" alt="PECETE"></p>

# PECETE

**Скрепите печатью каждый релиз. Публикуйте без отказов.**

[Română](README.ro.md) · [English](README.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · **Русский** · [Български](README.bg.md) · [Српски](README.sr.md) · [Македонски](README.mk.md) · [Polski](README.pl.md) · [Čeština](README.cs.md) · [Slovenčina](README.sk.md) · [Hrvatski](README.hr.md) · [Shqip](README.sq.md) · [Ελληνικά](README.el.md) · [Հայերեն](README.hy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Romani čhib](README.rmy.md) · [Русиньскый язык](README.rue.md) · [ייִדיש](README.yi.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

PECETE подписывает все ваши приложения с GitHub для каждой операционной системы, а затем осторожными волнами ведёт их в магазины. Бесплатно, локально и с открытым кодом.

**[Получить PECETE](https://github.com/chiuta/pecete/releases/latest)** · [Читать руководство](MANUAL.md) · [pecete.chiuta.ro](https://pecete.chiuta.ro/ru/)

## Что делает PECETE

- **Подпись везде**. Ключи Ed25519 для каждого приложения, хранилища ключей Android и аттестации, которые проверяют сами установщики.
- **Ключи, которые остаются вашими**. Зашифрованы на диске, никогда не вводятся в интерфейс и отправляются на GitHub только как секреты после шага подтверждения.
- **Волны, а не потоп**. Дневные лимиты, периоды наблюдения и аварийная остановка: сто отправок не похожи на спам.
- **Все магазины**. Более двадцати магазинов, пошаговые руководства, наборы для отправки и приложения, упорядоченные по шансу на одобрение.
- **Читает результаты**. Проверяет состояние в магазинах и сам продвигает ваш план, делая паузу после отказов.
- **Скриншоты и 27 языков**. Скриншоты в размерах магазинов, значки и локальный машинный перевод каждой карточки.
- **Страховка вне магазинов**. Obtainium, Scoop, Homebrew, AUR, AltStore, собственный репозиторий F-Droid и зеркала кода.
- **Качество перед отправкой**. Отмечает рискованные формулировки и пробелы доступности и пишет политику конфиденциальности по вашему реальному аудиту.

## Скриншоты и 27 языков

[![PECETE](docs/film/pecete-ru.jpg)](docs/film/pecete-ru.mp4)

<p align="center"><img src="docs/shots/gui-03.png" width="49%" alt=""> <img src="docs/shots/gui-09.png" width="49%" alt=""></p>

## Скачать PECETE

Выберите свою систему. Каждый пакет уже содержит Node.js, больше ничего устанавливать не нужно.

| | |
|---|---|
| **Windows** | [x64](https://github.com/chiuta/pecete/releases/download/v2.1.0/PECETE-2.1.0-windows-x64.zip) · [ARM64](https://github.com/chiuta/pecete/releases/download/v2.1.0/PECETE-2.1.0-windows-arm64.zip) |
| **macOS** | [Apple Silicon](https://github.com/chiuta/pecete/releases/download/v2.1.0/PECETE-2.1.0-macos-arm64.tar.gz) · [Intel](https://github.com/chiuta/pecete/releases/download/v2.1.0/PECETE-2.1.0-macos-x64.tar.gz) |
| **Linux** | [x64](https://github.com/chiuta/pecete/releases/download/v2.1.0/PECETE-2.1.0-linux-x64.tar.gz) · [ARM64](https://github.com/chiuta/pecete/releases/download/v2.1.0/PECETE-2.1.0-linux-arm64.tar.gz) |
| **Телефон и планшет** | [Android · Termux](https://github.com/chiuta/pecete/blob/main/INSTALL.md) · [iPhone · iPad · Codespaces](https://codespaces.new/chiuta/PECETE) |
| | [Исходный код](https://github.com/chiuta/pecete/releases/download/v2.1.0/PECETE-2.1.0-source.zip) · [Суммы SHA-256](https://github.com/chiuta/pecete/releases/download/v2.1.0/SHA256SUMS) · [Все релизы на GitHub](https://github.com/chiuta/pecete/releases) · [Руководство по установке](INSTALL.md) |

Нативного приложения нет: PECETE открывает локальный интерфейс в браузере. Пока не проверено на настоящем телефоне или Codespace.

**Rust edition:** New: a single-file Rust build, with no Node.js needed. Start the interface with “pecete gui”. Same file formats as the Node edition.

[Windows x64](https://github.com/chiuta/pecete/releases/download/v2.1.0/pecete-rust-2.1.0-windows-x64.zip) · [macOS Apple Silicon](https://github.com/chiuta/pecete/releases/download/v2.1.0/pecete-rust-2.1.0-macos-arm64.tar.gz) · [macOS Intel](https://github.com/chiuta/pecete/releases/download/v2.1.0/pecete-rust-2.1.0-macos-x64.tar.gz) · [Linux x64](https://github.com/chiuta/pecete/releases/download/v2.1.0/pecete-rust-2.1.0-linux-x64.tar.gz)

> Пакеты не подписаны купленным сертификатом, поэтому Windows или macOS могут попросить подтвердить первый запуск. Проверьте файл по суммам SHA-256 и аттестации GitHub.

## Начните за три шага

1. Установите Node.js 24+ и GitHub CLI, затем выполните gh auth login.
2. Запустите интерфейс:
   ```
   git clone https://github.com/chiuta/pecete.git && cd pecete && node pecete.mjs gui
   ```
3. Выберите приложения и нажмите «Установить подпись».

## Честно об ограничениях

- Windows SmartScreen и macOS Gatekeeper по-прежнему требуют сертификат признанного центра. PECETE делает каждый файл проверяемым и показывает бесплатные пути.
- Проверено на имитации магазинов и GitHub, но ещё не на настоящих аккаунтах магазинов. Лимиты в плане — наши оценки, а не правила магазинов.
- Переводы — черновики с машинной помощью. Носителей языка просим исправить их.

---

Свободное ПО по лицензии Apache-2.0. Без слежки, без cookie, без внешних запросов. [Apache-2.0](LICENSE) · [INSTALL](INSTALL.md) · [MANUAL](MANUAL.md) · [SECURITY](SECURITY.md)
