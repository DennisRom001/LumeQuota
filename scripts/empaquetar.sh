#!/usr/bin/env bash
# Crea en target/packager los instaladores del sistema donde se ejecuta, con el
# binario release ya compilado. Sin firmar: eso lo hace scripts/publicar.sh.
set -euo pipefail
cd "$(dirname "$0")/.."
SALIDA=${CARGO_TARGET_DIR:-target}/packager
rm -rf "$SALIDA"
empaquetar() { cargo packager --release --out-dir "$SALIDA" --formats "$@"; }

case "$(uname -s)" in
  Linux)
    export APPIMAGE_EXTRACT_AND_RUN=1 # las herramientas son AppImage: así no necesitan FUSE
    empaquetar appimage,deb
    # Para dpkg «2.0.0-alpha.1» es posterior a «2.0.0»; con «~» queda antes.
    deb=$(ls "$SALIDA"/*.deb); T=$(mktemp -d)
    dpkg-deb -R "$deb" "$T/deb"
    sed -i '/^Version:/s/-/~/' "$T/deb/DEBIAN/control"
    dpkg-deb --root-owner-group -b "$T/deb" "$deb"
    ;;
  Darwin)
    # A veces macOS no puede desmontar la imagen («Resource busy») y basta con repetir.
    for intento in 1 2 3; do
      if empaquetar app,dmg --target universal-apple-darwin; then break; fi
      [ "$intento" -lt 3 ] || exit 1
      hdiutil detach /Volumes/LumeQuota -force || true
      sleep 10; rm -rf "$SALIDA"
    done
    tar -C "$SALIDA" -czf "$SALIDA/LumeQuota.app.tar.gz" LumeQuota.app
    ;;
  *)
    empaquetar nsis
    # MSI solo admite versiones numéricas: el instalador dice 2.0.0; la app, la suya.
    cp Cargo.toml Cargo.lock "$SALIDA"
    trap 'mv "$SALIDA/Cargo.toml" "$SALIDA/Cargo.lock" .' EXIT
    sed -i '/^version = /s/-[^"]*//' Cargo.toml
    empaquetar wix
    ;;
esac
ls -l "$SALIDA"
