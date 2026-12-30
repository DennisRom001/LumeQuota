#!/usr/bin/env bash
# Actualiza de verdad una AppImage de versión anterior a la última publicada en
# GitHub, con el ratón, y comprueba que lo que no está bien firmado no se instala.
#   scripts/probar-actualizacion.sh <AppImage de una versión menor> [capturas]
set -uo pipefail
VIEJA=$(realpath "$1") SALIDA=${2:-pruebas}
[ -f "$VIEJA" ] || { echo "No existe $VIEJA"; exit 1; }
mkdir -p "$SALIDA"; SALIDA=$(realpath "$SALIDA")
T=$(mktemp -d); cd "$T"
export DISPLAY=:9 HOME=$T XDG_CONFIG_HOME=$T/.config APPIMAGE_EXTRACT_AND_RUN=1
unset APPIMAGE APPDIR
Xvfb :9 -screen 0 1280x800x24 >/dev/null 2>&1 & X=$!
trap 'pkill -x lumequota; kill $X; rm -rf "$T"' EXIT
sleep 1; openbox >/dev/null 2>&1 & sleep 1
mkdir bin; printf '#!/bin/sh\nprintf %%s "$1" >%s/enlace\n' "$T" >bin/xdg-open
chmod +x bin/xdg-open; export PATH=$T/bin:$PATH
PAGINA=https://github.com/DennisRom001/LumeQuota/releases/latest
fallos=0
ok() { if [ "$2" = "$3" ]; then echo "ok    $1"; else echo "FALLO $1: «$2», se esperaba «$3»"; fallos=1; fi; }
clic() { xdotool mousemove "$1" "$2"; sleep 0.2; xdotool click 1; sleep 0.6; }
foto() { xdotool mousemove 900 700; sleep 0.4; import -window root "$SALIDA/actualizar-$1.png"; }
hasta() { for _ in $(seq 120); do eval "$1" && return; sleep 0.5; done; }
cerrar() { pkill -x lumequota; hasta '! pgrep -x lumequota >/dev/null'; rm -f enlace; }
suma() { sha256sum "$1" | cut -d' ' -f1; }
ajustes() { # abre la app dada, espera a que busque y muestra Ajustes
  mkdir -p .config/LumeQuota
  printf 'tema=oscuro\nactualizaciones=si\nx=8\ny=8\n' >.config/LumeQuota/preferencias.conf
  "$@" 2>>errores & sleep 5
  clic 80 27; clic 315 84
  # El estado se pone verde al encontrar la versión.
  hasta 'import -window root -crop 140x16+32+297 -depth 8 txt:- | grep "#3[0-9A-F][BCD]" >/dev/null'
  foto "$CASO"; clic 285 305
  import -window root "$SALIDA/actualizar-$CASO-avance.png"
}
curl -fsSL --retry 3 https://github.com/DennisRom001/LumeQuota/releases/latest/download/SHA256SUMS.txt >sumas
NUEVA=$(awk '/AppImage$/{print $1}' sumas)

CASO=antes
cp "$VIEJA" LumeQuota.AppImage; chmod +x LumeQuota.AppImage
ajustes ./LumeQuota.AppImage
hasta '[ "$(suma LumeQuota.AppImage)" = "$NUEVA" ]'
ok "la AppImage es la publicada" "$(suma LumeQuota.AppImage)" "$NUEVA"
[ $fallos = 0 ] || { foto fallo; cat errores; exit 1; }
sleep 5; ok "queda una sola app abierta" "$(pgrep -cx lumequota)" 1
ok "sin restos" "$(ls -A | grep -c actualizacion)" 0
ok "no abre el navegador" "$(cat enlace 2>/dev/null)" ""
clic 80 27; clic 315 84; foto despues; cerrar

# Las dos siguientes usan los archivos sueltos de la AppImage, para poder alterarlos.
"$VIEJA" --appimage-extract >/dev/null
CASO=firma
llave=$(tr -d '\n' <"$OLDPWD/firma/lumequota.key.pub"); otra=${llave:0:-12}AAAA${llave: -8}
sed -i "s|$llave|$otra|" squashfs-root/usr/bin/lumequota
ok "llave cambiada" "$(grep -c "$otra" squashfs-root/usr/bin/lumequota)" 1
cp "$VIEJA" LumeQuota.AppImage; antes=$(suma LumeQuota.AppImage)
export APPDIR=$T/squashfs-root APPIMAGE=$T/LumeQuota.AppImage
ajustes squashfs-root/AppRun; hasta '[ -f enlace ]'; foto firma-despues
ok "con otra llave abre la página" "$(cat enlace)" "$PAGINA"
ok "y no toca la AppImage" "$(suma LumeQuota.AppImage)" "$antes"
ok "sigue abierta" "$(pgrep -cx lumequota)" 1
ok "sin restos" "$(ls -A | grep -c actualizacion)" 0
cerrar

CASO=permiso
touch .LumeQuota-actualizacion # impide crear la carpeta de trabajo
ajustes squashfs-root/AppRun; hasta '[ -f enlace ]'
ok "si no puede escribir abre la página" "$(cat enlace)" "$PAGINA"
ok "y no toca la AppImage" "$(suma LumeQuota.AppImage)" "$antes"
cerrar

CASO=portable
unset APPDIR APPIMAGE
ajustes squashfs-root/usr/bin/lumequota; hasta '[ -f enlace ]'
ok "una copia suelta abre la página" "$(cat enlace)" "$PAGINA"
grep -v "^$" errores | sort | uniq -c | head
exit $fallos
