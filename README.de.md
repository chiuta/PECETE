<p align="center"><img src="docs/seal.svg" width="148" alt="PECETE"></p>

# PECETE

**Jede Version besiegeln. Veröffentlichen, ohne abgelehnt zu werden.**

[Română](README.ro.md) · [English](README.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · **Deutsch** · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Русский](README.ru.md) · [Български](README.bg.md) · [Српски](README.sr.md) · [Македонски](README.mk.md) · [Polski](README.pl.md) · [Čeština](README.cs.md) · [Slovenčina](README.sk.md) · [Hrvatski](README.hr.md) · [Shqip](README.sq.md) · [Ελληνικά](README.el.md) · [Հայերեն](README.hy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Romani čhib](README.rmy.md) · [Русиньскый язык](README.rue.md) · [ייִדיש](README.yi.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

PECETE signiert alle Ihre GitHub-Apps für jedes Betriebssystem und führt sie dann in vorsichtigen Wellen in die App-Stores. Kostenlos, lokal und quelloffen.

**[PECETE holen](https://github.com/chiuta/pecete/releases/latest)** · [Handbuch lesen](MANUAL.md) · [pecete.chiuta.ro](https://pecete.chiuta.ro/de/)

## Was PECETE tut

- **Signieren überall**. Ed25519-Schlüssel pro App, Android-Keystores und Attestierungen, von den Installern selbst geprüft.
- **Schlüssel, die Ihnen bleiben**. Auf der Platte verschlüsselt, nie in die Oberfläche getippt, nur als Secrets hinter einer Freigabe an GitHub gesendet.
- **Wellen statt Flut**. Tageslimits, Beobachtungszeiten und ein Notaus sorgen dafür, dass hundert Einreichungen nicht wie Spam wirken.
- **Jeder Store**. Über zwanzig Stores, mit Schritt-für-Schritt-Anleitungen, Einreichungspaketen und Apps nach Annahmechance geordnet.
- **Liest die Ergebnisse**. Prüft den Status in den Stores und führt Ihren Plan selbstständig weiter, mit Pause nach Ablehnungen.
- **Screenshots und 27 Sprachen**. Screenshots in Store-Größen, Icons und lokale maschinelle Übersetzung jedes Eintrags.
- **Ein Sicherheitsnetz außerhalb der Stores**. Obtainium, Scoop, Homebrew, AUR, AltStore, ein eigenes F-Droid-Repository und Code-Spiegel.
- **Qualität vor dem Einreichen**. Markiert riskante Formulierungen und Barrieren und schreibt eine Datenschutzerklärung aus Ihrem echten Audit.

## Screenshots und 27 Sprachen

[![PECETE](docs/film/pecete-de.jpg)](docs/film/pecete-de.mp4)

<p align="center"><img src="docs/shots/gui-03.png" width="49%" alt=""> <img src="docs/shots/gui-09.png" width="49%" alt=""></p>

## PECETE herunterladen

Wählen Sie Ihr System. Jedes Paket enthält bereits Node.js, es muss nichts weiter installiert werden.

| | |
|---|---|
| **Windows** | [x64](https://github.com/chiuta/pecete/releases/download/v2.1.0/PECETE-2.1.0-windows-x64.zip) · [ARM64](https://github.com/chiuta/pecete/releases/download/v2.1.0/PECETE-2.1.0-windows-arm64.zip) |
| **macOS** | [Apple Silicon](https://github.com/chiuta/pecete/releases/download/v2.1.0/PECETE-2.1.0-macos-arm64.tar.gz) · [Intel](https://github.com/chiuta/pecete/releases/download/v2.1.0/PECETE-2.1.0-macos-x64.tar.gz) |
| **Linux** | [x64](https://github.com/chiuta/pecete/releases/download/v2.1.0/PECETE-2.1.0-linux-x64.tar.gz) · [ARM64](https://github.com/chiuta/pecete/releases/download/v2.1.0/PECETE-2.1.0-linux-arm64.tar.gz) |
| **Telefon und Tablet** | [Android · Termux](https://github.com/chiuta/pecete/blob/main/INSTALL.md) · [iPhone · iPad · Codespaces](https://codespaces.new/chiuta/PECETE) |
| | [Quellcode](https://github.com/chiuta/pecete/releases/download/v2.1.0/PECETE-2.1.0-source.zip) · [SHA-256-Summen](https://github.com/chiuta/pecete/releases/download/v2.1.0/SHA256SUMS) · [Alle Releases auf GitHub](https://github.com/chiuta/pecete/releases) · [Installationsanleitung](INSTALL.md) |

Es gibt keine native App: PECETE öffnet eine lokale Oberfläche im Browser. Noch nicht auf einem echten Telefon oder Codespace ausprobiert.

**Rust edition:** New: a single-file Rust build, with no Node.js needed. Start the interface with “pecete gui”. Same file formats as the Node edition.

[Windows x64](https://github.com/chiuta/pecete/releases/download/v2.1.0/pecete-rust-2.1.0-windows-x64.zip) · [macOS Apple Silicon](https://github.com/chiuta/pecete/releases/download/v2.1.0/pecete-rust-2.1.0-macos-arm64.tar.gz) · [macOS Intel](https://github.com/chiuta/pecete/releases/download/v2.1.0/pecete-rust-2.1.0-macos-x64.tar.gz) · [Linux x64](https://github.com/chiuta/pecete/releases/download/v2.1.0/pecete-rust-2.1.0-linux-x64.tar.gz)

> Die Pakete sind nicht mit einem gekauften Zertifikat signiert; Windows oder macOS kann daher beim ersten Start eine Bestätigung verlangen. Prüfen Sie die Datei mit den SHA-256-Summen und der GitHub-Attestierung.

## In drei Schritten starten

1. Node.js 24+ und GitHub CLI installieren, dann gh auth login ausführen.
2. Oberfläche starten:
   ```
   git clone https://github.com/chiuta/pecete.git && cd pecete && node pecete.mjs gui
   ```
3. Apps auswählen und auf „Signierung installieren“ klicken.

## Ehrlich bei den Grenzen

- Windows SmartScreen und macOS Gatekeeper verlangen weiterhin ein Zertifikat einer anerkannten Stelle. PECETE macht jede Datei überprüfbar und zeigt Ihnen die kostenlosen Wege.
- Gegen simulierte Stores und ein simuliertes GitHub getestet, noch nicht mit echten Store-Konten. Die Grenzen im Plan sind unsere Schätzungen, keine Store-Regeln.
- Die Übersetzungen sind maschinell unterstützte Entwürfe. Muttersprachler sind herzlich zur Korrektur eingeladen.

---

Freie Software unter Apache-2.0. Kein Tracking, keine Cookies, keine externen Anfragen. [Apache-2.0](LICENSE) · [INSTALL](INSTALL.md) · [MANUAL](MANUAL.md) · [SECURITY](SECURITY.md)
