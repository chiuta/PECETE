<p align="center"><img src="docs/seal.svg" width="148" alt="PECETE"></p>

# PECETE

**Sella cada versión. Publica sin que te rechacen.**

[Română](README.ro.md) · [English](README.md) · [Français](README.fr.md) · [Italiano](README.it.md) · **Español** · [Português](README.pt.md) · [Deutsch](README.de.md) · [Magyar](README.hu.md) · [Українська](README.uk.md) · [Русский](README.ru.md) · [Български](README.bg.md) · [Српски](README.sr.md) · [Македонски](README.mk.md) · [Polski](README.pl.md) · [Čeština](README.cs.md) · [Slovenčina](README.sk.md) · [Hrvatski](README.hr.md) · [Shqip](README.sq.md) · [Ελληνικά](README.el.md) · [Հայերեն](README.hy.md) · [Türkçe](README.tr.md) · [Qırımtatarca](README.crh.md) · [Romani čhib](README.rmy.md) · [Русиньскый язык](README.rue.md) · [ייִדיש](README.yi.md) · [Esperanto](README.eo.md) · [Latina](README.la.md)

PECETE firma todas tus apps de GitHub para cada sistema operativo y luego las lleva a las tiendas en oleadas cuidadosas. Gratis, local y de código abierto.

**[Obtener PECETE](https://github.com/chiuta/pecete/releases/latest)** · [Leer el manual](MANUAL.md) · [pecete.chiuta.ro](https://pecete.chiuta.ro/es/)

## Qué hace PECETE

- **Firma en todas partes**. Claves Ed25519 por app, keystores de Android y atestaciones, verificadas por los propios instaladores.
- **Claves que siguen siendo tuyas**. Cifradas en disco, nunca escritas en la interfaz, enviadas a GitHub solo como secretos, tras un paso de aprobación.
- **Oleadas, no inundaciones**. Límites diarios, periodos de observación y parada de emergencia: cien envíos no parecen spam.
- **Todas las tiendas**. Más de veinte tiendas, con guías paso a paso, kits de envío y apps ordenadas por su probabilidad de aceptación.
- **Lee los resultados**. Comprueba el estado en las tiendas y avanza tu plan solo, con una pausa tras los rechazos.
- **Capturas y 27 idiomas**. Capturas con el tamaño de cada tienda, iconos y traducción automática local de cada ficha.
- **Una red de seguridad fuera de las tiendas**. Obtainium, Scoop, Homebrew, AUR, AltStore, tu propio repositorio F-Droid y espejos del código.
- **Calidad antes de enviar**. Señala redacciones arriesgadas y fallos de accesibilidad, y redacta una política de privacidad a partir de tu auditoría real.

## Capturas y 27 idiomas

[![PECETE](docs/film/pecete-es.jpg)](docs/film/pecete-es.mp4)

<p align="center"><img src="docs/shots/gui-03.png" width="49%" alt=""> <img src="docs/shots/gui-09.png" width="49%" alt=""></p>

## Descargar PECETE

Elige tu sistema. Cada paquete ya incluye Node.js, así que no hay nada más que instalar.

| | |
|---|---|
| **Windows** | [x64](https://github.com/chiuta/pecete/releases/download/v2.1.0/PECETE-2.1.0-windows-x64.zip) · [ARM64](https://github.com/chiuta/pecete/releases/download/v2.1.0/PECETE-2.1.0-windows-arm64.zip) |
| **macOS** | [Apple Silicon](https://github.com/chiuta/pecete/releases/download/v2.1.0/PECETE-2.1.0-macos-arm64.tar.gz) · [Intel](https://github.com/chiuta/pecete/releases/download/v2.1.0/PECETE-2.1.0-macos-x64.tar.gz) |
| **Linux** | [x64](https://github.com/chiuta/pecete/releases/download/v2.1.0/PECETE-2.1.0-linux-x64.tar.gz) · [ARM64](https://github.com/chiuta/pecete/releases/download/v2.1.0/PECETE-2.1.0-linux-arm64.tar.gz) |
| **Teléfono y tableta** | [Android · Termux](https://github.com/chiuta/pecete/blob/main/INSTALL.md) · [iPhone · iPad · Codespaces](https://codespaces.new/chiuta/PECETE) |
| | [Código fuente](https://github.com/chiuta/pecete/releases/download/v2.1.0/PECETE-2.1.0-source.zip) · [Sumas SHA-256](https://github.com/chiuta/pecete/releases/download/v2.1.0/SHA256SUMS) · [Todas las versiones en GitHub](https://github.com/chiuta/pecete/releases) · [Guía de instalación](INSTALL.md) |

No hay aplicación nativa: PECETE abre una interfaz local en el navegador. Aún no se ha probado en un teléfono ni en un Codespace reales.

**Rust edition:** New: a single-file Rust build, with no Node.js needed. Start the interface with “pecete gui”. Same file formats as the Node edition.

[Windows x64](https://github.com/chiuta/pecete/releases/download/v2.1.0/pecete-rust-2.1.0-windows-x64.zip) · [macOS Apple Silicon](https://github.com/chiuta/pecete/releases/download/v2.1.0/pecete-rust-2.1.0-macos-arm64.tar.gz) · [macOS Intel](https://github.com/chiuta/pecete/releases/download/v2.1.0/pecete-rust-2.1.0-macos-x64.tar.gz) · [Linux x64](https://github.com/chiuta/pecete/releases/download/v2.1.0/pecete-rust-2.1.0-linux-x64.tar.gz)

> Los paquetes no están firmados con un certificado comprado, así que Windows o macOS pueden pedirte confirmar el primer arranque. Comprueba el archivo con las sumas SHA-256 y la atestación de GitHub.

## Empieza en tres pasos

1. Instala Node.js 24+ y GitHub CLI y ejecuta gh auth login.
2. Inicia la interfaz:
   ```
   git clone https://github.com/chiuta/pecete.git && cd pecete && node pecete.mjs gui
   ```
3. Elige tus apps y pulsa «Instalar la firma».

## Honesto con sus límites

- Windows SmartScreen y macOS Gatekeeper siguen exigiendo un certificado de una autoridad reconocida. PECETE hace verificable cada archivo y te muestra las vías gratuitas.
- Probado con tiendas y GitHub simulados, todavía no con cuentas reales de tiendas. Los límites del plan son nuestras estimaciones, no reglas de las tiendas.
- Las traducciones son borradores asistidos por máquina. Los hablantes nativos están invitados a corregirlas.

---

Software libre con licencia Apache-2.0. Sin rastreo, sin cookies, sin peticiones externas. [Apache-2.0](LICENSE) · [INSTALL](INSTALL.md) · [MANUAL](MANUAL.md) · [SECURITY](SECURITY.md)
