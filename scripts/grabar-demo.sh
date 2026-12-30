#!/usr/bin/env bash
# Dentro del contenedor: graba docs/demo.gif con la app real y registros inventados.
#   scripts/grabar-demo.sh [binario] [salida.gif]
set -euo pipefail
BIN=${1:-/target/release/lumequota}; SALIDA=${2:-/salida/demo.gif}
export DISPLAY=:7 HOME=/tmp/casa XDG_CONFIG_HOME=/tmp/casa/.config CLAUDE_CONFIG_DIR=/tmp/registros
CONF=$XDG_CONFIG_HOME/LumeQuota/preferencias.conf
CUADROS=$(mktemp -d); LISTA=(); N=0; X=560; Y=420
mkdir -p "$(dirname "$CONF")"
bash "$(dirname "$0")/registros-sinteticos.sh" "$CLAUDE_CONFIG_DIR"
USO_CLAUDE=34 bash "$(dirname "$0")/programas-falsos.sh" /tmp/falso
touch /tmp/falso/sesion-claude /tmp/falso/sesion-codex; export PATH=/tmp/falso:$PATH
printf 'tema=oscuro\nactualizaciones=no\nx=8\ny=8\n' >"$CONF"
Xvfb :7 -screen 0 1280x800x24 >/dev/null 2>&1 & sleep 0.7
xsetroot -solid '#6F8580'
openbox >/dev/null 2>&1 & picom --backend xrender >/dev/null 2>&1 &
eval "$(dbus-launch --sh-syntax)"; sleep 0.7

# foto <centésimas>: un cuadro, con el puntero dibujado encima.
foto() {
  N=$((N + 1)); local c; c=$(printf '%s/%04d.png' "$CUADROS" "$N")
  import -window root -crop 812x662+0+0 +repage "$c"
  LISTA+=(-delay "$1" '(' "$c" -fill white -stroke black -draw
    "translate $X,$Y polygon 0,0 0,16 4,12.5 6.5,18 9,17 6.5,11.5 11.5,11.5" ')')
}
ir() { # x y pasos
  local x0=$X y0=$Y i
  for i in $(seq 1 "$3"); do
    X=$((x0 + ($1 - x0) * i / $3)); Y=$((y0 + ($2 - y0) * i / $3))
    xdotool mousemove "$X" "$Y"; foto 4
  done
}
clic() { xdotool click 1; sleep 0.5; foto "$1"; }
rodar() { for _ in $(seq 1 "$1"); do xdotool click "$2"; sleep 0.12; foto 7; done; }

"$BIN" 2>/dev/null & PID=$!; sleep 1.5
xdotool mousemove $X $Y; foto 60
ir 80 27 8; clic 130                       # abre el panel
ir 170 140 5; clic 130                     # detalle de Claude
rodar 6 5; foto 90; rodar 6 4
ir 341 531 6; xdotool mousedown 1; sleep 0.2
ir 801 651 10; sleep 0.2; xdotool mouseup 1; sleep 0.4; foto 220   # dos columnas
ir 35 84 8; clic 160                       # inicio en dos columnas
ir 775 84 8; clic 60                       # ajustes
ir 330 163 8; clic 80    # tema claro
ir 35 84 5; clic 220
kill $PID
convert -loop 0 "${LISTA[@]}" +dither -colors 128 -layers OptimizeTransparency "$SALIDA"
ls -l "$SALIDA"
