<p align="center"><img src="docs/seal.svg" width="148" alt="PECETE"></p>

# PECETE

**Запечатайте каждый выпуск. Публікуйте без одмітаня.**

[Română](README.ro.md) · [English](README.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Русский](README.ru.md) · [Български](README.bg.md) · [Српски](README.sr.md) · [Македонски](README.mk.md) · [Polski](README.pl.md) · [Čeština](README.cs.md) · [Slovenčina](README.sk.md) · [Hrvatski](README.hr.md) · [Shqip](README.sq.md) · [Ελληνικά](README.el.md) · [Հայերեն](README.hy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Romani čhib](README.rmy.md) · **Русиньскый язык** · [ייִדיש](README.yi.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

PECETE підписує вшыткы вашы аплікації з GitHub про каждый операчный систем, потім їх обачливыма вогнями веде до крамів. Безплатно, локално і з одкрытым кодом.

**[Достати PECETE](https://github.com/chiuta/pecete/releases/latest)** · [Прочітати порадник](MANUAL.md) · [pecete.chiuta.ro](https://pecete.chiuta.ro/rue/)

## Што робить PECETE

- **Підпис всюды**. Ключі Ed25519 про кажду аплікацію, сховища ключів Android і атестації, котры перевіряють самы інсталяторы.
- **Ключі, што зістають вашы**. Зашыфрованы на диску, ніколи не вводжены до інтерфейсу, на GitHub ідуть лем яко тайны, по кроку схваленя.
- **Вогні, не потоп**. Дённы ліміты, періоды сполупозераня і аварійне запыненя: сто подань не выглядать як спам.
- **Вшыткы крамы**. Вецей як двадцять крамів, покрокові порадникы, набіры на подаваня і аплікації впорядкованы по шанси на схваленя.
- **Чітать результаты**. Перевіряє став в крамах і сам двигать плян, по одмітаню робить паузу.
- **Знимкы екрану і 27 языків**. Знимкы екрану в розмірах крамів, іконы і локалный машинный переклад каждого описа.
- **Забезпечіня поза крамами**. Obtainium, Scoop, Homebrew, AUR, AltStore, властне сховище F-Droid і дзеркала кода.
- **Якость перед поданём**. Позначує ризиковы формулації і недостачі доступности а пише политику конфіденцийности по вашім справдашнім аудіті.

## Знимкы екрану і 27 языків

[![PECETE](docs/film/pecete-rue.jpg)](docs/film/pecete-rue.mp4)

<p align="center"><img src="docs/shots/gui-03.png" width="49%" alt=""> <img src="docs/shots/gui-09.png" width="49%" alt=""></p>

## Скачати PECETE

Выберьте свою сістему. Кажде пакеты уж міст Node.js, тому нич друге не треба інсталовати.

| | |
|---|---|
| **Windows** | [x64](https://github.com/chiuta/pecete/releases/download/v2.1.0/PECETE-2.1.0-windows-x64.zip) · [ARM64](https://github.com/chiuta/pecete/releases/download/v2.1.0/PECETE-2.1.0-windows-arm64.zip) |
| **macOS** | [Apple Silicon](https://github.com/chiuta/pecete/releases/download/v2.1.0/PECETE-2.1.0-macos-arm64.tar.gz) · [Intel](https://github.com/chiuta/pecete/releases/download/v2.1.0/PECETE-2.1.0-macos-x64.tar.gz) |
| **Linux** | [x64](https://github.com/chiuta/pecete/releases/download/v2.1.0/PECETE-2.1.0-linux-x64.tar.gz) · [ARM64](https://github.com/chiuta/pecete/releases/download/v2.1.0/PECETE-2.1.0-linux-arm64.tar.gz) |
| **Телефон і планшет** | [Android · Termux](https://github.com/chiuta/pecete/blob/main/INSTALL.md) · [iPhone · iPad · Codespaces](https://codespaces.new/chiuta/PECETE) |
| | [Выхідный код](https://github.com/chiuta/pecete/releases/download/v2.1.0/PECETE-2.1.0-source.zip) · [Суммы SHA-256](https://github.com/chiuta/pecete/releases/download/v2.1.0/SHA256SUMS) · [Вшыткы выданя на GitHub](https://github.com/chiuta/pecete/releases) · [Порадник з інсталації](INSTALL.md) |

Рідной апликації нєт: PECETE одкрывать локалный інтерфейс у проглядачу. Ищі не пробуваны на правдивім телефонї або Codespace.

**Rust edition:** New: a single-file Rust build, with no Node.js needed. Start the interface with “pecete gui”. Same file formats as the Node edition.

[Windows x64](https://github.com/chiuta/pecete/releases/download/v2.1.0/pecete-rust-2.1.0-windows-x64.zip) · [macOS Apple Silicon](https://github.com/chiuta/pecete/releases/download/v2.1.0/pecete-rust-2.1.0-macos-arm64.tar.gz) · [macOS Intel](https://github.com/chiuta/pecete/releases/download/v2.1.0/pecete-rust-2.1.0-macos-x64.tar.gz) · [Linux x64](https://github.com/chiuta/pecete/releases/download/v2.1.0/pecete-rust-2.1.0-linux-x64.tar.gz)

> Пакеты не підписаны куплёным сертіфікатом, тому Windows або macOS можуть попросити потвердити перше пущіня. Перевірьте файл суммами SHA-256 і атестаціёв GitHub.

## Зачніт в трёх кроках

1. Встановте Node.js 24+ і GitHub CLI, потім выконайте gh auth login.
2. Запустіть інтерфейс:
   ```
   git clone https://github.com/chiuta/pecete.git && cd pecete && node pecete.mjs gui
   ```
3. Выберьте аплікації і натисніть «Встановити підписуваня».

## Чесно о обмеженях

- Windows SmartScreen і macOS Gatekeeper дотеперь хочуть сертификат од узнаного органу. PECETE робить каждый файл придатный на перевіркy і указує безплатны шляхы.
- Перевірене на імітованых крамах і GitHub, ещі не на справдашніх рахунках крамів. Ліміты в плані — наші оцінкы, не правила крамів.
- Переклады — чорнівкы з машиновов поміччу. Рідных говорячіх просиме їх справити.

---

Вільне програмове забезпечіня з ліцензіёв Apache-2.0. Без слідованя, без cookie, без внішніх запросів. [Apache-2.0](LICENSE) · [INSTALL](INSTALL.md) · [MANUAL](MANUAL.md) · [SECURITY](SECURITY.md)
