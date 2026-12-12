<p align="center"><img src="docs/seal.svg" width="148" alt="PECETE"></p>

# PECETE

**Opieczętuj każde wydanie. Publikuj bez odrzuceń.**

[Română](README.ro.md) · [English](README.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Русский](README.ru.md) · [Български](README.bg.md) · [Српски](README.sr.md) · [Македонски](README.mk.md) · **Polski** · [Čeština](README.cs.md) · [Slovenčina](README.sk.md) · [Hrvatski](README.hr.md) · [Shqip](README.sq.md) · [Ελληνικά](README.el.md) · [Հայերեն](README.hy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Romani čhib](README.rmy.md) · [Русиньскый язык](README.rue.md) · [ייִדיש](README.yi.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

PECETE podpisuje wszystkie Twoje aplikacje z GitHuba dla każdego systemu operacyjnego, a potem ostrożnymi falami wprowadza je do sklepów. Za darmo, lokalnie i na otwartym kodzie.

**[Pobierz PECETE](https://github.com/chiuta/pecete/archive/refs/heads/main.zip)** · [Przeczytaj podręcznik](MANUAL.md) · [pecete.chiuta.ro](https://pecete.chiuta.ro/pl/)

## Co robi PECETE

- **Podpisywanie wszędzie**. Klucze Ed25519 dla każdej aplikacji, magazyny kluczy Androida i atestacje weryfikowane przez same instalatory.
- **Klucze, które zostają Twoje**. Szyfrowane na dysku, nigdy nie wpisywane w interfejsie, wysyłane do GitHuba tylko jako sekrety, za krokiem zatwierdzenia.
- **Fale, nie powódź**. Dzienne limity, okresy obserwacji i wyłącznik awaryjny sprawiają, że sto zgłoszeń nie wygląda jak spam.
- **Każdy sklep**. Ponad dwadzieścia sklepów, przewodniki krok po kroku, zestawy zgłoszeniowe i aplikacje uszeregowane według szans akceptacji.
- **Czyta wyniki**. Sprawdza stan w sklepach i sam posuwa plan naprzód, z przerwą po odrzuceniach.
- **Zrzuty ekranu i 27 języków**. Zrzuty ekranu w rozmiarach sklepów, ikony i lokalne tłumaczenie maszynowe każdej karty.
- **Siatka bezpieczeństwa poza sklepami**. Obtainium, Scoop, Homebrew, AUR, AltStore, własne repozytorium F-Droid i lustra kodu.
- **Jakość przed zgłoszeniem**. Wskazuje ryzykowne sformułowania i braki w dostępności oraz pisze politykę prywatności na podstawie Twojego prawdziwego audytu.

## Zrzuty ekranu i 27 języków

[![PECETE](docs/film/pecete-pl.jpg)](docs/film/pecete-pl.mp4)

<p align="center"><img src="docs/shots/gui-03.png" width="49%" alt=""> <img src="docs/shots/gui-09.png" width="49%" alt=""></p>

## Zacznij w trzech krokach

1. Zainstaluj Node.js 24+ i GitHub CLI, a potem uruchom gh auth login.
2. Uruchom interfejs:
   ```
   git clone https://github.com/chiuta/pecete.git && cd pecete && node pecete.mjs gui
   ```
3. Wybierz aplikacje i kliknij „Zainstaluj podpisywanie”.

## Szczerze o ograniczeniach

- Windows SmartScreen i macOS Gatekeeper nadal wymagają certyfikatu uznanego organu. PECETE czyni każdy plik weryfikowalnym i pokazuje bezpłatne drogi.
- Testowane na symulowanych sklepach i GitHubie, jeszcze nie na prawdziwych kontach w sklepach. Limity w planie to nasze szacunki, nie zasady sklepów.
- Tłumaczenia to szkice wspomagane maszynowo. Native speakerów serdecznie prosimy o poprawki.

---

Wolne oprogramowanie na licencji Apache-2.0. Bez śledzenia, bez cookies, bez zewnętrznych zapytań. [Apache-2.0](LICENSE) · [INSTALL](INSTALL.md) · [MANUAL](MANUAL.md) · [SECURITY](SECURITY.md)
