<p align="center"><img src="docs/seal.svg" width="148" alt="PECETE"></p>

# PECETE

**Scellez chaque version. Publiez sans être rejeté.**

[Română](README.ro.md) · [English](README.md) · **Français** · [Italiano](README.it.md) · [Español](README.es.md) · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Русский](README.ru.md) · [Български](README.bg.md) · [Српски](README.sr.md) · [Македонски](README.mk.md) · [Polski](README.pl.md) · [Čeština](README.cs.md) · [Slovenčina](README.sk.md) · [Hrvatski](README.hr.md) · [Shqip](README.sq.md) · [Ελληνικά](README.el.md) · [Հայերեն](README.hy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Romani čhib](README.rmy.md) · [Русиньскый язык](README.rue.md) · [ייִדיש](README.yi.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

PECETE signe toutes vos applications GitHub pour chaque système d’exploitation, puis les conduit vers les boutiques par vagues prudentes. Gratuit, local et libre.

**[Obtenir PECETE](https://github.com/chiuta/pecete/releases/latest)** · [Lire le manuel](MANUAL.md) · [pecete.chiuta.ro](https://pecete.chiuta.ro/fr/)

## Ce que fait PECETE

- **Signature partout**. Clés Ed25519 par application, keystores Android et attestations, vérifiées par les installateurs eux-mêmes.
- **Des clés qui restent à vous**. Chiffrées sur le disque, jamais saisies dans l’interface, envoyées à GitHub uniquement comme secrets, derrière une étape d’approbation.
- **Des vagues, pas un déluge**. Plafonds quotidiens, périodes d’observation et arrêt d’urgence : cent soumissions ne ressemblent pas à du spam.
- **Toutes les boutiques**. Plus de vingt boutiques, avec guides pas à pas, kits de soumission et applications classées selon leurs chances d’acceptation.
- **Lit les résultats**. Vérifie l’état dans les boutiques et fait avancer votre plan seul, avec une pause après les refus.
- **Captures d’écran et 27 langues**. Captures aux tailles des boutiques, icônes et traduction automatique locale de chaque fiche.
- **Un filet de sécurité hors des boutiques**. Obtainium, Scoop, Homebrew, AUR, AltStore, votre propre dépôt F-Droid et miroirs du code.
- **La qualité avant l’envoi**. Repère les formulations risquées et les lacunes d’accessibilité, et rédige une politique de confidentialité à partir de votre audit réel.

## Captures d’écran et 27 langues

[![PECETE](docs/film/pecete-fr.jpg)](docs/film/pecete-fr.mp4)

<p align="center"><img src="docs/shots/gui-03.png" width="49%" alt=""> <img src="docs/shots/gui-09.png" width="49%" alt=""></p>

## Télécharger PECETE

Choisissez votre système. Chaque paquet contient déjà Node.js : rien d’autre à installer.

| | |
|---|---|
| **Windows** | [x64](https://github.com/chiuta/pecete/releases/download/v2.1.0/PECETE-2.1.0-windows-x64.zip) · [ARM64](https://github.com/chiuta/pecete/releases/download/v2.1.0/PECETE-2.1.0-windows-arm64.zip) |
| **macOS** | [Apple Silicon](https://github.com/chiuta/pecete/releases/download/v2.1.0/PECETE-2.1.0-macos-arm64.tar.gz) · [Intel](https://github.com/chiuta/pecete/releases/download/v2.1.0/PECETE-2.1.0-macos-x64.tar.gz) |
| **Linux** | [x64](https://github.com/chiuta/pecete/releases/download/v2.1.0/PECETE-2.1.0-linux-x64.tar.gz) · [ARM64](https://github.com/chiuta/pecete/releases/download/v2.1.0/PECETE-2.1.0-linux-arm64.tar.gz) |
| **Téléphone et tablette** | [Android · Termux](https://github.com/chiuta/pecete/blob/main/INSTALL.md) · [iPhone · iPad · Codespaces](https://codespaces.new/chiuta/PECETE) |
| | [Code source](https://github.com/chiuta/pecete/releases/download/v2.1.0/PECETE-2.1.0-source.zip) · [Sommes SHA-256](https://github.com/chiuta/pecete/releases/download/v2.1.0/SHA256SUMS) · [Toutes les versions sur GitHub](https://github.com/chiuta/pecete/releases) · [Guide d’installation](INSTALL.md) |

Il n’y a pas d’application native : PECETE ouvre une interface locale dans le navigateur. Pas encore essayé sur un vrai téléphone ni un vrai Codespace.

**Rust edition:** New: a single-file Rust build, with no Node.js needed. Start the interface with “pecete gui”. Same file formats as the Node edition.

[Windows x64](https://github.com/chiuta/pecete/releases/download/v2.1.0/pecete-rust-2.1.0-windows-x64.zip) · [macOS Apple Silicon](https://github.com/chiuta/pecete/releases/download/v2.1.0/pecete-rust-2.1.0-macos-arm64.tar.gz) · [macOS Intel](https://github.com/chiuta/pecete/releases/download/v2.1.0/pecete-rust-2.1.0-macos-x64.tar.gz) · [Linux x64](https://github.com/chiuta/pecete/releases/download/v2.1.0/pecete-rust-2.1.0-linux-x64.tar.gz)

> Les paquets ne sont pas signés avec un certificat acheté ; Windows ou macOS peut donc demander de confirmer le premier lancement. Vérifiez le fichier avec les sommes SHA-256 et l’attestation GitHub.

## Démarrer en trois étapes

1. Installez Node.js 24+ et GitHub CLI, puis lancez gh auth login.
2. Démarrez l’interface :
   ```
   git clone https://github.com/chiuta/pecete.git && cd pecete && node pecete.mjs gui
   ```
3. Choisissez vos applications et cliquez sur « Installer la signature ».

## Honnête sur ses limites

- Windows SmartScreen et macOS Gatekeeper exigent toujours un certificat d’une autorité reconnue. PECETE rend chaque fichier vérifiable et vous indique les voies gratuites.
- Testé sur des boutiques et un GitHub simulés, pas encore sur de vrais comptes de boutiques. Les limites du plan sont nos estimations, pas des règles des boutiques.
- Les traductions sont des brouillons assistés par machine. Les locuteurs natifs sont chaleureusement invités à les corriger.

---

Logiciel libre sous Apache-2.0. Aucun pistage, aucun cookie, aucune requête externe. [Apache-2.0](LICENSE) · [INSTALL](INSTALL.md) · [MANUAL](MANUAL.md) · [SECURITY](SECURITY.md)
