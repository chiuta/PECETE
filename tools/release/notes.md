## PECETE {{VERSION}}

Pachete gata de pornit, cu Node.js inclus (nu instalezi nimic în plus):

| Sistem | Arhivă | Pornire |
|---|---|---|
| Windows 10/11 (x64, ARM64) | `PECETE-{{VERSION}}-windows-*.zip` | dezarhivează, dublu clic pe `PECETE.bat` |
| macOS (Apple Silicon, Intel) | `PECETE-{{VERSION}}-macos-*.tar.gz` | dezarhivează, clic dreapta → Deschide pe `PECETE.command` |
| Linux (x64, ARM64) | `PECETE-{{VERSION}}-linux-*.tar.gz` | `./PECETE.sh` |
| Android | `install-termux.sh` (în arhiva sursă) | în Termux: vezi `INSTALL.md` |
| iPhone, iPad, orice telefon | GitHub Codespaces | vezi `INSTALL.md` |

**Varianta Rust (nouă):** `pecete-rust-{{VERSION}}-<sistem>.tar.gz` / `.zip` (linux-x64, windows-x64, macos-arm64, macos-x64): un singur executabil, fără Node.js; pornești interfața cu `pecete gui`. Testată pe Linux, Windows și macOS în CI (binarul macOS Intel este compilat încrucișat și nu a rulat). Aceleași formate ca varianta Node.

`PECETE-{{VERSION}}-source.zip` conține doar kitul (cere Node.js 24 sau mai nou).

**Verificare:** compară sumele cu `SHA256SUMS`; arhivele au și atestare de proveniență GitHub (`gh attestation verify <fișier> -R chiuta/PECETE`).

**Limite spuse deschis:** pachetele nu sunt semnate cu un certificat de la o autoritate recunoscută, deci Windows SmartScreen și macOS Gatekeeper pot afișa avertismente la prima pornire. Nu există aplicație nativă pentru iOS sau Android: PECETE rulează pe un computer, în Termux sau în Codespaces. Pachetele sunt testate doar pe Linux; pe Windows și macOS nu au fost încă rulate.
