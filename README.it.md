<p align="center"><img src="docs/seal.svg" width="148" alt="PECETE"></p>

# PECETE

**Sigilla ogni versione. Pubblica senza farti respingere.**

[Română](README.ro.md) · [English](README.md) · [Français](README.fr.md) · **Italiano** · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Русский](README.ru.md) · [Български](README.bg.md) · [Српски](README.sr.md) · [Македонски](README.mk.md) · [Polski](README.pl.md) · [Čeština](README.cs.md) · [Slovenčina](README.sk.md) · [Hrvatski](README.hr.md) · [Shqip](README.sq.md) · [Ελληνικά](README.el.md) · [Հայերեն](README.hy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Romani čhib](README.rmy.md) · [Русиньскый язык](README.rue.md) · [ייִדיש](README.yi.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

PECETE firma tutte le tue app GitHub per ogni sistema operativo, poi le porta negli store a ondate caute. Gratuito, locale e open source.

**[Scarica PECETE](https://github.com/chiuta/pecete/releases/latest)** · [Leggi il manuale](MANUAL.md) · [pecete.chiuta.ro](https://pecete.chiuta.ro/it/)

## Cosa fa PECETE

- **Firma ovunque**. Chiavi Ed25519 per app, keystore Android e attestazioni, verificate dagli installer stessi.
- **Chiavi che restano tue**. Cifrate su disco, mai digitate nell’interfaccia, inviate a GitHub solo come segreti, dietro un passaggio di approvazione.
- **Ondate, non diluvi**. Limiti giornalieri, periodi di osservazione e arresto d’emergenza: cento invii non sembrano spam.
- **Ogni store**. Oltre venti store, con guide passo passo, kit di invio e app ordinate per probabilità di accettazione.
- **Legge i risultati**. Controlla lo stato negli store e fa avanzare il piano da solo, con una pausa dopo i rifiuti.
- **Schermate e 27 lingue**. Schermate nelle dimensioni degli store, icone e traduzione automatica locale di ogni scheda.
- **Una rete di sicurezza fuori dagli store**. Obtainium, Scoop, Homebrew, AUR, AltStore, un tuo repository F-Droid e mirror del codice.
- **Qualità prima dell’invio**. Segnala formulazioni rischiose e lacune di accessibilità e scrive un’informativa sulla privacy dal tuo audit reale.

## Schermate e 27 lingue

[![PECETE](docs/film/pecete-it.jpg)](docs/film/pecete-it.mp4)

<p align="center"><img src="docs/shots/gui-03.png" width="49%" alt=""> <img src="docs/shots/gui-09.png" width="49%" alt=""></p>

## Scarica PECETE

Scegli il tuo sistema. Ogni pacchetto contiene già Node.js, quindi non devi installare altro.

| | |
|---|---|
| **Windows** | [x64](https://github.com/chiuta/pecete/releases/download/v2.1.0/PECETE-2.1.0-windows-x64.zip) · [ARM64](https://github.com/chiuta/pecete/releases/download/v2.1.0/PECETE-2.1.0-windows-arm64.zip) |
| **macOS** | [Apple Silicon](https://github.com/chiuta/pecete/releases/download/v2.1.0/PECETE-2.1.0-macos-arm64.tar.gz) · [Intel](https://github.com/chiuta/pecete/releases/download/v2.1.0/PECETE-2.1.0-macos-x64.tar.gz) |
| **Linux** | [x64](https://github.com/chiuta/pecete/releases/download/v2.1.0/PECETE-2.1.0-linux-x64.tar.gz) · [ARM64](https://github.com/chiuta/pecete/releases/download/v2.1.0/PECETE-2.1.0-linux-arm64.tar.gz) |
| **Telefono e tablet** | [Android · Termux](https://github.com/chiuta/pecete/blob/main/INSTALL.md) · [iPhone · iPad · Codespaces](https://codespaces.new/chiuta/PECETE) |
| | [Codice sorgente](https://github.com/chiuta/pecete/releases/download/v2.1.0/PECETE-2.1.0-source.zip) · [Somme SHA-256](https://github.com/chiuta/pecete/releases/download/v2.1.0/SHA256SUMS) · [Tutte le versioni su GitHub](https://github.com/chiuta/pecete/releases) · [Guida all’installazione](INSTALL.md) |

Non esiste un’app nativa: PECETE apre un’interfaccia locale nel browser. Non ancora provato su un telefono o un Codespace reale.

**Rust edition:** New: a single-file Rust build, with no Node.js needed. Start the interface with “pecete gui”. Same file formats as the Node edition.

[Windows x64](https://github.com/chiuta/pecete/releases/download/v2.1.0/pecete-rust-2.1.0-windows-x64.zip) · [macOS Apple Silicon](https://github.com/chiuta/pecete/releases/download/v2.1.0/pecete-rust-2.1.0-macos-arm64.tar.gz) · [macOS Intel](https://github.com/chiuta/pecete/releases/download/v2.1.0/pecete-rust-2.1.0-macos-x64.tar.gz) · [Linux x64](https://github.com/chiuta/pecete/releases/download/v2.1.0/pecete-rust-2.1.0-linux-x64.tar.gz)

> I pacchetti non sono firmati con un certificato acquistato, quindi Windows o macOS possono chiedere di confermare il primo avvio. Controlla il file con le somme SHA-256 e l’attestazione GitHub.

## Parti in tre passi

1. Installa Node.js 24+ e GitHub CLI, poi esegui gh auth login.
2. Avvia l’interfaccia:
   ```
   git clone https://github.com/chiuta/pecete.git && cd pecete && node pecete.mjs gui
   ```
3. Scegli le app e premi «Installa la firma».

## Onesto sui suoi limiti

- Windows SmartScreen e macOS Gatekeeper richiedono ancora un certificato di un’autorità riconosciuta. PECETE rende ogni file verificabile e ti indica le strade gratuite.
- Testato su store e GitHub simulati, non ancora su account store reali. I limiti del piano sono nostre stime, non regole degli store.
- Le traduzioni sono bozze assistite da macchina. I madrelingua sono calorosamente invitati a correggerle.

---

Software libero con licenza Apache-2.0. Nessun tracciamento, nessun cookie, nessuna richiesta esterna. [Apache-2.0](LICENSE) · [INSTALL](INSTALL.md) · [MANUAL](MANUAL.md) · [SECURITY](SECURITY.md)
