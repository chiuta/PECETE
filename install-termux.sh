#!/data/data/com.termux/files/usr/bin/sh
# SPDX-License-Identifier: Apache-2.0
# Instalare PECETE pe Android, în Termux (https://termux.dev, din F-Droid). Nu folosește root.
set -eu
pkg update -y
pkg install -y nodejs git gh
node -e "process.exit(Number(process.versions.node.split('.')[0])>=24?0:1)" || { echo "Node.js $(node -v) e prea vechi: PECETE cere 24 sau mai nou. Rulează 'pkg upgrade' și încearcă din nou."; exit 1; }
DIR="${PECETE_DIR:-$HOME/PECETE}"
if [ -d "$DIR/.git" ]; then git -C "$DIR" pull --ff-only; else git clone --depth 1 https://github.com/chiuta/PECETE.git "$DIR"; fi
cat <<MSG

Gata. Pornește interfața cu:
  cd "$DIR" && node pecete.mjs gui --no-open
apoi deschide în browserul telefonului adresa http://127.0.0.1:... afișată (se folosește o singură dată).
Autentifică-te la GitHub cu: gh auth login
MSG
