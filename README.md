<p align="center"><img src="docs/seal.svg" width="148" alt="PECETE"></p>

# PECETE

**Seal every release. Publish without getting rejected.**

[Română](README.ro.md) · **English** · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Русский](README.ru.md) · [Български](README.bg.md) · [Српски](README.sr.md) · [Македонски](README.mk.md) · [Polski](README.pl.md) · [Čeština](README.cs.md) · [Slovenčina](README.sk.md) · [Hrvatski](README.hr.md) · [Shqip](README.sq.md) · [Ελληνικά](README.el.md) · [Հայերեն](README.hy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Romani čhib](README.rmy.md) · [Русиньскый язык](README.rue.md) · [ייִדיש](README.yi.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

PECETE signs all your GitHub apps for every operating system, then walks them into the app stores in careful waves. Free, local and open source.

**[Get PECETE](https://github.com/chiuta/pecete/releases/latest)** · [Read the manual](MANUAL.md) · [pecete.chiuta.ro](https://pecete.chiuta.ro/en/)

## What PECETE does

- **Signing everywhere**. Per-app Ed25519 keys, Android keystores and attestations, verified by the installers themselves.
- **Keys that stay yours**. Encrypted on disk, never typed into the interface, sent to GitHub only as secrets behind an approval step.
- **Waves, not floods**. Daily caps, observation periods and a kill switch keep a hundred submissions from looking like spam.
- **Every store**. Over twenty stores, with step-by-step guides, submission kits and apps ranked by their odds of acceptance.
- **Reads the results**. Checks store status and moves your plan forward on its own, pausing after rejections.
- **Screenshots and 27 languages**. Store-sized screenshots, icons and local machine translation of every listing.
- **A safety net outside the stores**. Obtainium, Scoop, Homebrew, AUR, AltStore, your own F-Droid repository and code mirrors.
- **Quality before you submit**. Flags risky wording and accessibility gaps, and writes a privacy policy from your real audit.

## Screenshots and 27 languages

[![PECETE](docs/film/pecete-en.jpg)](docs/film/pecete-en.mp4)

<p align="center"><img src="docs/shots/gui-03.png" width="49%" alt=""> <img src="docs/shots/gui-09.png" width="49%" alt=""></p>

## Download PECETE

Pick your system. Every package already contains Node.js, so there is nothing else to install.

| | |
|---|---|
| **Windows** | [x64](https://github.com/chiuta/pecete/releases/download/v2.1.0/PECETE-2.1.0-windows-x64.zip) · [ARM64](https://github.com/chiuta/pecete/releases/download/v2.1.0/PECETE-2.1.0-windows-arm64.zip) |
| **macOS** | [Apple Silicon](https://github.com/chiuta/pecete/releases/download/v2.1.0/PECETE-2.1.0-macos-arm64.tar.gz) · [Intel](https://github.com/chiuta/pecete/releases/download/v2.1.0/PECETE-2.1.0-macos-x64.tar.gz) |
| **Linux** | [x64](https://github.com/chiuta/pecete/releases/download/v2.1.0/PECETE-2.1.0-linux-x64.tar.gz) · [ARM64](https://github.com/chiuta/pecete/releases/download/v2.1.0/PECETE-2.1.0-linux-arm64.tar.gz) |
| **Phone and tablet** | [Android · Termux](https://github.com/chiuta/pecete/blob/main/INSTALL.md) · [iPhone · iPad · Codespaces](https://codespaces.new/chiuta/PECETE) |
| | [Source code](https://github.com/chiuta/pecete/releases/download/v2.1.0/PECETE-2.1.0-source.zip) · [SHA-256 sums](https://github.com/chiuta/pecete/releases/download/v2.1.0/SHA256SUMS) · [All releases on GitHub](https://github.com/chiuta/pecete/releases) · [Installation guide](INSTALL.md) |

There is no native app: PECETE opens a local interface in the browser. Not yet tried on a real phone or Codespace.

**Rust edition:** New: a single-file Rust build, with no Node.js needed. Start the interface with “pecete gui”. Same file formats as the Node edition.

[Windows x64](https://github.com/chiuta/pecete/releases/download/v2.1.0/pecete-rust-2.1.0-windows-x64.zip) · [macOS Apple Silicon](https://github.com/chiuta/pecete/releases/download/v2.1.0/pecete-rust-2.1.0-macos-arm64.tar.gz) · [macOS Intel](https://github.com/chiuta/pecete/releases/download/v2.1.0/pecete-rust-2.1.0-macos-x64.tar.gz) · [Linux x64](https://github.com/chiuta/pecete/releases/download/v2.1.0/pecete-rust-2.1.0-linux-x64.tar.gz)

> The packages are not signed with a purchased certificate, so Windows or macOS may ask you to confirm the first launch. Check the file with the SHA-256 sums and the GitHub attestation.

## Start in three steps

1. Install Node.js 24+ and GitHub CLI, then run gh auth login.
2. Start the interface:
   ```
   git clone https://github.com/chiuta/pecete.git && cd pecete && node pecete.mjs gui
   ```
3. Choose your apps and press “Install signing”.

## Honest about its limits

- Windows SmartScreen and macOS Gatekeeper still need a certificate from a recognised authority. PECETE makes every file verifiable and points you to the free routes.
- Tested against simulated stores and GitHub, not yet against live store accounts. The limits in the plan are our estimates, not store rules.
- Translations are machine-assisted drafts. Native speakers are warmly invited to correct them.

---

Free software under Apache-2.0. No tracking, no cookies, no external requests. [Apache-2.0](LICENSE) · [INSTALL](INSTALL.md) · [MANUAL](MANUAL.md) · [SECURITY](SECURITY.md)

## Quality and security

Checked locally: `cargo fmt --check` on `rust/` — fails (formatting differences, not yet fixed); `cargo clippy` and `cargo test` on `rust/` — not completed (timed out in the build environment, so not claimed as passing); `cargo audit` — not run (tool unavailable); `node --test` — not completed (timed out). Vulnerability reporting: see [SECURITY.md](SECURITY.md). Dependency updates: Dependabot (cargo, npm, GitHub Actions).
