# Instalare PECETE pe toate platformele

PECETE cere Node.js 24 sau mai nou. Pachetele din [Releases](https://github.com/chiuta/PECETE/releases) îl includ, deci nu instalezi nimic.

## Calculator

| Sistem | Pași |
|---|---|
| **Windows** | Descarcă `PECETE-<versiune>-windows-x64.zip` (sau `arm64`), dezarhivează, dublu clic pe `PECETE.bat`. Dacă SmartScreen avertizează: *Mai multe informații → Rulează oricum*. Avertismentul apare pentru că pachetul nu are certificat de la o autoritate recunoscută; sumele SHA-256 și atestarea te lasă să verifici arhiva. |
| **macOS** | Descarcă `…-macos-arm64.tar.gz` (Apple Silicon) sau `…-macos-x64.tar.gz` (Intel), dezarhivează, clic dreapta pe `PECETE.command` → *Deschide*. |
| **Linux** | Descarcă `…-linux-x64.tar.gz` sau `…-linux-arm64.tar.gz`, `tar -xzf`, apoi `./PECETE.sh`. |
| **Cu Node.js deja instalat** | `git clone https://github.com/chiuta/PECETE.git && cd PECETE && node pecete.mjs gui` |

Autentifică-te înainte la GitHub cu `gh auth login` ([GitHub CLI](https://cli.github.com)).

## Telefon și tabletă

PECETE nu are aplicație nativă pentru telefon: este un program Node.js care deschide o interfață locală în browser. Două drumuri, ambele cu aceeași interfață:

**Android, în Termux** (instalat din F-Droid):

```sh
pkg install -y curl && curl -fsSL https://raw.githubusercontent.com/chiuta/PECETE/main/install-termux.sh | sh
cd ~/PECETE && node pecete.mjs gui --no-open
```

Deschide apoi în browserul telefonului adresa `http://127.0.0.1:…` afișată. Dacă preferi să citești scriptul înainte, descarcă-l și rulează-l manual.

**iPhone, iPad, Android, fără instalare locală: GitHub Codespaces**

1. Pe pagina depozitului: *Code → Codespaces → Create codespace*. Depozitul include `.devcontainer/devcontainer.json` (Node.js recent și GitHub CLI).
2. În terminalul Codespace: `gh auth login`, apoi `node pecete.mjs gui --no-open --port 4747`.
3. Deschide adresa „port redirecționat” afișată în terminal (portul rămâne privat, cu autentificarea GitHub).

Starea pe fiecare cale: Termux și Codespaces nu au fost încă încercate pe un telefon sau pe un Codespace real; verificarea de gazdă pentru Codespaces a fost testată doar local, cu variabilele de mediu simulate.

## Verificarea descărcării

```sh
sha256sum -c SHA256SUMS --ignore-missing
gh attestation verify PECETE-<versiune>-linux-x64.tar.gz -R chiuta/PECETE
```

## Varianta Rust (2.1.0)

Din versiunea 2.1.0, fiecare release conține și un executabil Rust, fără Node.js: `pecete-rust-<versiune>-<sistem>.tar.gz` sau `.zip`
(Windows x64, macOS Apple Silicon, macOS Intel, Linux x64). Dezarhivează, apoi:

```
./pecete gui        # interfața locală, la http://127.0.0.1:7733, cu cheie de lansare unică
./pecete sign|verify|audit|rank|rollout|health|selfcheck|keygen
```

Formatele (chei, semnături, seif, registru) sunt aceleași ca la varianta Node, deci le poți folosi alternativ. Binarul macOS Intel este compilat încrucișat și nu a fost rulat pe un Mac Intel. Pentru ghidul de compilare vezi `rust/README.md`.
