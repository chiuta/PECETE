<p align="center"><img src="docs/seal.svg" width="148" alt="PECETE"></p>

# PECETE

**Sele cada versão. Publique sem ser rejeitado.**

[Română](README.ro.md) · [English](README.md) · [Français](README.fr.md) · [Italiano](README.it.md) · [Español](README.es.md) · **Português** · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Русский](README.ru.md) · [Български](README.bg.md) · [Српски](README.sr.md) · [Македонски](README.mk.md) · [Polski](README.pl.md) · [Čeština](README.cs.md) · [Slovenčina](README.sk.md) · [Hrvatski](README.hr.md) · [Shqip](README.sq.md) · [Ελληνικά](README.el.md) · [Հայերեն](README.hy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Romani čhib](README.rmy.md) · [Русиньскый язык](README.rue.md) · [ייִדיש](README.yi.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

O PECETE assina todas as suas apps do GitHub para cada sistema operativo e leva-as às lojas em ondas cuidadosas. Gratuito, local e de código aberto.

**[Obter o PECETE](https://github.com/chiuta/pecete/releases/latest)** · [Ler o manual](MANUAL.md) · [pecete.chiuta.ro](https://pecete.chiuta.ro/pt/)

## O que o PECETE faz

- **Assinatura em todo o lado**. Chaves Ed25519 por app, keystores Android e atestações, verificadas pelos próprios instaladores.
- **Chaves que continuam suas**. Cifradas no disco, nunca digitadas na interface, enviadas ao GitHub apenas como segredos, com um passo de aprovação.
- **Ondas, não inundações**. Limites diários, períodos de observação e paragem de emergência: cem envios não parecem spam.
- **Todas as lojas**. Mais de vinte lojas, com guias passo a passo, kits de envio e apps ordenadas pela probabilidade de aceitação.
- **Lê os resultados**. Verifica o estado nas lojas e avança o plano sozinho, com pausa após rejeições.
- **Capturas de ecrã e 27 idiomas**. Capturas nos tamanhos das lojas, ícones e tradução automática local de cada ficha.
- **Uma rede de segurança fora das lojas**. Obtainium, Scoop, Homebrew, AUR, AltStore, o seu próprio repositório F-Droid e espelhos do código.
- **Qualidade antes de enviar**. Assinala formulações arriscadas e falhas de acessibilidade e escreve uma política de privacidade a partir da sua auditoria real.

## Capturas de ecrã e 27 idiomas

[![PECETE](docs/film/pecete-pt.jpg)](docs/film/pecete-pt.mp4)

<p align="center"><img src="docs/shots/gui-03.png" width="49%" alt=""> <img src="docs/shots/gui-09.png" width="49%" alt=""></p>

## Transferir o PECETE

Escolha o seu sistema. Cada pacote já inclui o Node.js, por isso não há mais nada a instalar.

| | |
|---|---|
| **Windows** | [x64](https://github.com/chiuta/pecete/releases/download/v2.1.0/PECETE-2.1.0-windows-x64.zip) · [ARM64](https://github.com/chiuta/pecete/releases/download/v2.1.0/PECETE-2.1.0-windows-arm64.zip) |
| **macOS** | [Apple Silicon](https://github.com/chiuta/pecete/releases/download/v2.1.0/PECETE-2.1.0-macos-arm64.tar.gz) · [Intel](https://github.com/chiuta/pecete/releases/download/v2.1.0/PECETE-2.1.0-macos-x64.tar.gz) |
| **Linux** | [x64](https://github.com/chiuta/pecete/releases/download/v2.1.0/PECETE-2.1.0-linux-x64.tar.gz) · [ARM64](https://github.com/chiuta/pecete/releases/download/v2.1.0/PECETE-2.1.0-linux-arm64.tar.gz) |
| **Telemóvel e tablet** | [Android · Termux](https://github.com/chiuta/pecete/blob/main/INSTALL.md) · [iPhone · iPad · Codespaces](https://codespaces.new/chiuta/PECETE) |
| | [Código-fonte](https://github.com/chiuta/pecete/releases/download/v2.1.0/PECETE-2.1.0-source.zip) · [Somas SHA-256](https://github.com/chiuta/pecete/releases/download/v2.1.0/SHA256SUMS) · [Todas as versões no GitHub](https://github.com/chiuta/pecete/releases) · [Guia de instalação](INSTALL.md) |

Não há aplicação nativa: o PECETE abre uma interface local no navegador. Ainda não foi experimentado num telemóvel nem num Codespace reais.

**Rust edition:** New: a single-file Rust build, with no Node.js needed. Start the interface with “pecete gui”. Same file formats as the Node edition.

[Windows x64](https://github.com/chiuta/pecete/releases/download/v2.1.0/pecete-rust-2.1.0-windows-x64.zip) · [macOS Apple Silicon](https://github.com/chiuta/pecete/releases/download/v2.1.0/pecete-rust-2.1.0-macos-arm64.tar.gz) · [macOS Intel](https://github.com/chiuta/pecete/releases/download/v2.1.0/pecete-rust-2.1.0-macos-x64.tar.gz) · [Linux x64](https://github.com/chiuta/pecete/releases/download/v2.1.0/pecete-rust-2.1.0-linux-x64.tar.gz)

> Os pacotes não estão assinados com um certificado comprado, por isso o Windows ou o macOS podem pedir que confirme o primeiro arranque. Verifique o ficheiro com as somas SHA-256 e a atestação do GitHub.

## Comece em três passos

1. Instale o Node.js 24+ e o GitHub CLI e execute gh auth login.
2. Inicie a interface:
   ```
   git clone https://github.com/chiuta/pecete.git && cd pecete && node pecete.mjs gui
   ```
3. Escolha as apps e prima «Instalar a assinatura».

## Honesto quanto aos limites

- O Windows SmartScreen e o macOS Gatekeeper continuam a exigir um certificado de uma autoridade reconhecida. O PECETE torna cada ficheiro verificável e mostra-lhe os caminhos gratuitos.
- Testado com lojas e GitHub simulados, ainda não com contas reais de lojas. Os limites do plano são estimativas nossas, não regras das lojas.
- As traduções são rascunhos assistidos por máquina. Os falantes nativos são convidados a corrigi-las.

---

Software livre sob Apache-2.0. Sem rastreio, sem cookies, sem pedidos externos. [Apache-2.0](LICENSE) · [INSTALL](INSTALL.md) · [MANUAL](MANUAL.md) · [SECURITY](SECURITY.md)
