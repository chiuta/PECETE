#!/bin/sh
# Generat de PECETE pentru __APP__ (__REPO__).
# Descarcă ultima versiune din GitHub, verifică semnătura Ed25519 + SHA-256 și instalează în contul tău.
# curl nu marchează fișierele ca „descărcate din browser”, deci macOS nu mai afișează Gatekeeper pentru ele.
set -eu
REPO='__REPO__'
APP='__APP__'
API="${PECETE_API:-https://api.github.com}"
PUB='__PUBKEY__'

die() { echo "EROARE: $*" >&2; exit 1; }
need() { command -v "$1" >/dev/null 2>&1 || die "lipsește comanda $1"; }
need curl; need uname

os=$(uname -s | tr 'A-Z' 'a-z'); arch=$(uname -m)
case "$os" in
  linux)  osre='linux' ;;
  darwin) osre='macos|darwin|osx' ;;
  *) die "sistem neacceptat: $os (pe Windows folosește install.ps1)" ;;
esac
case "$arch" in
  x86_64|amd64)  are='x86_64|amd64|x64' ;;
  aarch64|arm64) are='aarch64|arm64' ;;
  *) die "arhitectură neacceptată: $arch" ;;
esac

tmp=$(mktemp -d); trap 'rm -rf "$tmp"' EXIT INT TERM
curl -fsSL "$API/repos/$REPO/releases/latest" -o "$tmp/rel.json" || die "nu pot citi ultima versiune"
urls=$(grep -o '"browser_download_url": *"[^"]*"' "$tmp/rel.json" | sed 's/.*"\(http[^"]*\)"$/\1/')
pick() { printf '%s\n' "$urls" | grep -Eiv '\.(sig|sigstore\.json|pub|json)$|SHA256SUMS|PECETE-TAG|source\.tar\.gz' | grep -Ei "$1" ; }
asset=$(pick "$osre" | grep -Ei "$are" | head -n1 || true)
[ -n "$asset" ] || asset=$(pick "$osre" | head -n1 || true)
[ -n "$asset" ] || die "nu am găsit un fișier pentru $os/$arch în ultima versiune"
name=${asset##*/}
base=${asset%/*}

echo "Descarc $name ..."
curl -fsSL "$asset" -o "$tmp/$name"
curl -fsSL "$base/SHA256SUMS" -o "$tmp/SHA256SUMS" || die "lipsește SHA256SUMS în versiune (aplicația nu e semnată cu PECETE)"
curl -fsSL "$base/SHA256SUMS.sig" -o "$tmp/SHA256SUMS.sig" || die "lipsește SHA256SUMS.sig"

verified=0
printf '%s\n' "$PUB" > "$tmp/pub.pem"
if command -v node >/dev/null 2>&1; then
  node -e 'const c=require("crypto"),f=require("fs");const k=c.createPublicKey(f.readFileSync(process.argv[1]));
process.exit(c.verify(null,f.readFileSync(process.argv[2]),k,Buffer.from(f.readFileSync(process.argv[3],"utf8").trim(),"base64"))?0:1)' \
    "$tmp/pub.pem" "$tmp/SHA256SUMS" "$tmp/SHA256SUMS.sig" || die "SEMNĂTURĂ INVALIDĂ. Nu instalez."
  verified=1
elif command -v openssl >/dev/null 2>&1 && openssl pkeyutl -help 2>&1 | grep -q rawin; then
  openssl base64 -d -A -in "$tmp/SHA256SUMS.sig" -out "$tmp/sig.bin"
  openssl pkeyutl -verify -pubin -inkey "$tmp/pub.pem" -rawin -in "$tmp/SHA256SUMS" -sigfile "$tmp/sig.bin" >/dev/null 2>&1 \
    || die "SEMNĂTURĂ INVALIDĂ. Nu instalez."
  verified=1
elif [ "${PECETE_ALLOW_UNVERIFIED:-0}" = 1 ]; then
  echo "Atenție: nu pot verifica semnătura (instalează node sau openssl 3). Continui doar cu suma SHA-256, la cererea ta." >&2
else
  die "nu pot verifica semnătura: instalează node sau openssl 3 (sau setează PECETE_ALLOW_UNVERIFIED=1 pe răspunderea ta)."
fi
if [ "$verified" = 1 ] && command -v openssl >/dev/null 2>&1; then
  kid=$(openssl pkey -pubin -in "$tmp/pub.pem" -outform DER 2>/dev/null | { sha256sum 2>/dev/null || shasum -a 256; } | cut -c1-16)
  [ -z "${PECETE_KEYID:-}" ] || [ "$kid" = "$PECETE_KEYID" ] || die "cheia publică ($kid) nu este cea așteptată ($PECETE_KEYID). Nu instalez."
  echo "Cheia PECETE: $kid"
fi
if [ "$verified" = 1 ]; then # semnătura trebuie să fie a ACESTEI versiuni, nu a uneia vechi reîncărcate
  tag=$(grep -o '"tag_name": *"[^"]*"' "$tmp/rel.json" | head -n1 | sed 's/.*"\([^"]*\)"$/\1/')
  th=$(printf 'pecete-tag:%s' "$tag" | { sha256sum 2>/dev/null || shasum -a 256; } | cut -d' ' -f1)
  grep -q "^$th  PECETE-TAG\$" "$tmp/SHA256SUMS" || die "semnătura nu este legată de versiunea $tag (posibilă versiune veche reîncărcată). Nu instalez."
fi

want=$(grep "  $name\$" "$tmp/SHA256SUMS" | cut -d' ' -f1 || true)
[ -n "$want" ] || die "$name nu apare în SHA256SUMS"
if command -v sha256sum >/dev/null 2>&1; then got=$(sha256sum "$tmp/$name" | cut -d' ' -f1); else got=$(shasum -a 256 "$tmp/$name" | cut -d' ' -f1); fi
[ "$got" = "$want" ] || die "suma SHA-256 nu corespunde. Nu instalez."
[ "$verified" = 1 ] && echo "Semnătură PECETE validă, versiune corectă, SHA-256 corect." || echo "SHA-256 corect (semnătura neverificată)."

data="${XDG_DATA_HOME:-$HOME/.local/share}/$APP"; bin="$HOME/.local/bin"
mkdir -p "$data" "$bin"
link() { [ -f "$1" ] && chmod +x "$1" && ln -sf "$1" "$bin/$APP" && echo "Instalat: $bin/$APP (adaugă $bin în PATH dacă lipsește)"; }
adhoc() { [ "$os" = darwin ] && command -v codesign >/dev/null 2>&1 && codesign --force --deep -s - "$1" >/dev/null 2>&1 || true; }

case "$name" in
  *.tar.gz|*.tgz)
    need tar; tar -xzf "$tmp/$name" -C "$data"
    f=$(find "$data" -maxdepth 3 -type f -name "$APP" | head -n1 || true)
    [ -n "$f" ] && { adhoc "$f"; link "$f"; } || echo "Extras în $data" ;;
  *.zip)
    need unzip; unzip -oq "$tmp/$name" -d "$data"
    appdir=$(find "$data" -maxdepth 2 -name '*.app' -type d | head -n1 || true)
    if [ "$os" = darwin ] && [ -n "$appdir" ]; then
      mkdir -p "$HOME/Applications"; rm -rf "$HOME/Applications/$(basename "$appdir")"
      mv "$appdir" "$HOME/Applications/"; adhoc "$HOME/Applications/$(basename "$appdir")"
      echo "Instalat în $HOME/Applications/$(basename "$appdir")"
    else
      f=$(find "$data" -maxdepth 3 -type f -name "$APP" | head -n1 || true)
      [ -n "$f" ] && { adhoc "$f"; link "$f"; } || echo "Extras în $data"
    fi ;;
  *.dmg)
    need hdiutil; mnt=$(mktemp -d)
    hdiutil attach -nobrowse -quiet -mountpoint "$mnt" "$tmp/$name"
    mkdir -p "$HOME/Applications"; cp -R "$mnt"/*.app "$HOME/Applications/"
    hdiutil detach -quiet "$mnt"; echo "Instalat în $HOME/Applications" ;;
  *.AppImage|*.appimage)
    cp "$tmp/$name" "$data/$name"; link "$data/$name" ;;
  *.deb|*.rpm)
    cp "$tmp/$name" "$HOME/$name"; echo "Pachet verificat: $HOME/$name. Instalează-l cu managerul de pachete (sudo)." ;;
  *)
    cp "$tmp/$name" "$data/$APP"; adhoc "$data/$APP"; link "$data/$APP" ;;
esac
