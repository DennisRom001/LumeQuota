#!/usr/bin/env bash
# Prepara los archivos de una versión: nombres públicos, firmas, latest.json y
# SHA256SUMS.txt. La llave privada llega solo por variables de entorno.
#   scripts/publicar.sh v2.0.0-alpha.1 <carpeta con los instaladores> <destino> <llave pública>
set -euo pipefail
TAG=$1 ORIGEN=$2 DESTINO=$3 PUBLICA=$4
VERSION=${TAG#v}
BASE=https://github.com/${GITHUB_REPOSITORY:-DennisRom001/LumeQuota}/releases/download/$TAG
: "${CARGO_PACKAGER_SIGN_PRIVATE_KEY:?}" "${CARGO_PACKAGER_SIGN_PRIVATE_KEY_PASSWORD:?}"
T=$(mktemp -d); trap 'rm -rf "$T"' EXIT
mkdir "$DESTINO"
base64 -d <"$PUBLICA" >"$T/publica"

copiar() { # sufijo original, sufijo público
  mapfile -t f < <(find "$ORIGEN" -type f -name "*$1")
  [ ${#f[@]} = 1 ] || { echo "::error::Se esperaba un archivo *$1 y hay ${#f[@]}"; exit 1; }
  ARCHIVO=$DESTINO/LumeQuota_${VERSION}_$2
  cp "${f[0]}" "$ARCHIVO"
}

copiar .dmg universal.dmg
while read -r original publico formato claves; do
  copiar "$original" "$publico"
  cargo-packager signer sign "$ARCHIVO" >/dev/null
  base64 -d <"$ARCHIVO.sig" >"$T/firma"
  minisign -Vq -m "$ARCHIVO" -x "$T/firma" -p "$T/publica" ||
    { echo "::error::La firma de $publico no corresponde a la llave pública"; exit 1; }
  for clave in $claves; do
    jq -n --arg c "$clave" --rawfile s "$ARCHIVO.sig" --arg u "$BASE/$(basename "$ARCHIVO")" --arg f "$formato" \
      '{($c): {signature: ($s | rtrimstr("\n")), url: $u, format: $f}}'
  done
  rm "$ARCHIVO.sig"
done >"$T/plataformas" <<'L'
-setup.exe x64-setup.exe nsis windows-x86_64-nsis
.msi x64_en-US.msi wix windows-x86_64-msi
.app.tar.gz universal.app.tar.gz app darwin-aarch64-app darwin-x86_64-app
.AppImage amd64.AppImage appimage linux-x86_64-appimage
.deb amd64.deb appimage linux-x86_64-deb
L
jq -s --arg v "$VERSION" --arg n "LumeQuota $TAG" --arg d "$(date -u +%Y-%m-%dT%H:%M:%SZ)" \
  '{version: $v, notes: $n, pub_date: $d, platforms: add}' "$T/plataformas" >"$DESTINO/latest.json"
(cd "$DESTINO" && sha256sum -- * >"$T/sumas" && mv "$T/sumas" SHA256SUMS.txt)
ls -l "$DESTINO"
