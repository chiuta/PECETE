<p align="center"><img src="docs/seal.svg" width="148" alt="PECETE"></p>

# PECETE

**Засвідчуйте кожен випуск. Публікуйте без відмов.**

[Română](README.ro.md) · [English](README.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · **Українська** · [Русский](README.ru.md) · [Български](README.bg.md) · [Српски](README.sr.md) · [Македонски](README.mk.md) · [Polski](README.pl.md) · [Čeština](README.cs.md) · [Slovenčina](README.sk.md) · [Hrvatski](README.hr.md) · [Shqip](README.sq.md) · [Ελληνικά](README.el.md) · [Հայերեն](README.hy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Romani čhib](README.rmy.md) · [Русиньскый язык](README.rue.md) · [ייִדיש](README.yi.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

PECETE підписує всі ваші застосунки з GitHub для кожної операційної системи, а потім обережними хвилями веде їх до магазинів. Безкоштовно, локально й з відкритим кодом.

**[Отримати PECETE](https://github.com/chiuta/pecete/archive/refs/heads/main.zip)** · [Читати посібник](MANUAL.md) · [pecete.chiuta.ro](https://pecete.chiuta.ro/uk/)

## Що робить PECETE

- **Підпис усюди**. Ключі Ed25519 для кожного застосунку, сховища ключів Android і атестації, які перевіряють самі інсталятори.
- **Ключі, що лишаються вашими**. Зашифровані на диску, ніколи не вводяться в інтерфейс і надсилаються на GitHub лише як секрети за кроком підтвердження.
- **Хвилі, а не потоп**. Денні ліміти, періоди спостереження й аварійна зупинка: сто подань не схожі на спам.
- **Усі магазини**. Понад двадцять магазинів, покрокові посібники, набори для подання та застосунки, упорядковані за шансом на схвалення.
- **Читає результати**. Перевіряє стан у магазинах і сам просуває ваш план, роблячи паузу після відмов.
- **Знімки екрана і 27 мов**. Знімки екрана в розмірах магазинів, піктограми та локальний машинний переклад кожної сторінки.
- **Страховка поза магазинами**. Obtainium, Scoop, Homebrew, AUR, AltStore, власний репозиторій F-Droid і дзеркала коду.
- **Якість перед поданням**. Позначає ризиковані формулювання та прогалини доступності й пише політику конфіденційності за вашим реальним аудитом.

## Знімки екрана і 27 мов

[![PECETE](docs/film/pecete-uk.jpg)](docs/film/pecete-uk.mp4)

<p align="center"><img src="docs/shots/gui-03.png" width="49%" alt=""> <img src="docs/shots/gui-09.png" width="49%" alt=""></p>

## Почніть за три кроки

1. Встановіть Node.js 24+ і GitHub CLI, потім виконайте gh auth login.
2. Запустіть інтерфейс:
   ```
   git clone https://github.com/chiuta/pecete.git && cd pecete && node pecete.mjs gui
   ```
3. Оберіть застосунки й натисніть «Встановити підписування».

## Чесно про обмеження

- Windows SmartScreen і macOS Gatekeeper, як і раніше, потребують сертифіката визнаного органу. PECETE робить кожен файл придатним до перевірки й показує безкоштовні шляхи.
- Перевірено на імітованих магазинах і GitHub, ще не на справжніх облікових записах магазинів. Ліміти в плані — наші оцінки, а не правила магазинів.
- Переклади — чернетки з машинною допомогою. Носіїв мови щиро просимо їх виправити.

---

Вільне програмне забезпечення за ліцензією Apache-2.0. Без стеження, без cookie, без зовнішніх запитів. [Apache-2.0](LICENSE) · [INSTALL](INSTALL.md) · [MANUAL](MANUAL.md) · [SECURITY](SECURITY.md)
