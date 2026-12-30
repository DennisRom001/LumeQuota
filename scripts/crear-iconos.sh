#!/usr/bin/env bash
# Dentro del contenedor: saca de los SVG los íconos de cada sistema.
#   scripts/dk.sh scripts/crear-iconos.sh
set -euo pipefail
cd "$(dirname "$0")/../assets/icons"
T=$(mktemp -d)
dibujar() { resvg -w "$2" -h "$2" "$1" "$3"; }
# Hasta 32 px el trazo fino se pierde: ahí se usa el dibujo simplificado de la bandeja.
for n in 16 20 24 32; do dibujar bandeja.svg $n "$T/$n.png"; done
for n in 40 48 64 128 256 512; do dibujar app/icon.svg $n "$T/$n.png"; done
cp "$T/32.png" app/32x32.png
for n in 128 256 512; do cp "$T/$n.png" app/${n}x$n.png; done
convert "$T"/{16,20,24,32,40,48,64,256}.png app/icon.ico
# macOS deja un margen alrededor: el dibujo ocupa 824 de cada 1024 puntos.
sed 's/viewBox="0 0 512 512"/viewBox="-57 -57 626 626"/' app/icon.svg >"$T/mac.svg"
for n in 32 64 128 256 512 1024; do dibujar "$T/mac.svg" $n "$T/mac$n.png"; done
python3 - "$T" app/icon.icns <<'P'
import struct, sys
tipos = {"ic11": 32, "ic12": 64, "ic07": 128, "ic08": 256, "ic13": 256, "ic09": 512, "ic14": 512, "ic10": 1024}
partes = b""
for tipo, lado in tipos.items():
    png = open(f"{sys.argv[1]}/mac{lado}.png", "rb").read()
    partes += tipo.encode() + struct.pack(">I", len(png) + 8) + png
open(sys.argv[2], "wb").write(b"icns" + struct.pack(">I", len(partes) + 8) + partes)
P
ls -l app
