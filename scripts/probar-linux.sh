#!/usr/bin/env bash
# Dentro del contenedor: maneja la app con ratón real en Xvfb, comprueba el
# resultado y deja capturas en /salida.
set -uo pipefail
BIN=${1:-/target/release/lumequota}
export DISPLAY=:7 HOME=/tmp/casa XDG_CONFIG_HOME=/tmp/casa/.config
CONF=$XDG_CONFIG_HOME/LumeQuota/preferencias.conf
mkdir -p "$(dirname "$CONF")" /salida
Xvfb :7 -screen 0 1280x800x24 >/dev/null 2>&1 &
sleep 0.7
xsetroot -solid '#4C6A92'
openbox >/dev/null 2>&1 & picom --backend xrender >/dev/null 2>&1 &
eval "$(dbus-launch --sh-syntax)"
sleep 0.7
# Navegador falso: anota la dirección que recibe.
mkdir -p /tmp/falso; printf '#!/bin/sh\nprintf %%s "$1" >/tmp/enlace\n' >/tmp/falso/xdg-open
chmod +x /tmp/falso/xdg-open; export PATH=/tmp/falso:$PATH
fallos=0
espera() { sleep "${1:-0.6}"; }
ok() { if [ "$2" = "$3" ]; then echo "ok    $1: $2"; else echo "FALLO $1: «$2», se esperaba «$3»"; fallos=1; fi; }
ventanas() { xdotool search --onlyvisible --class lumequota 2>/dev/null; }
cuantas() { ventanas | wc -l; }
geo() { xdotool getwindowgeometry --shell "$1" | awk -F= '/^(X|Y|WIDTH|HEIGHT)=/{printf "%s ",$2}'; }
clic() { xdotool mousemove "$1" "$2"; sleep 0.1; xdotool click 1; espera; }
abrir() { "$BIN" ${MODO---ejemplo} 2>/tmp/err.log & PID=$!; espera 1.2; }

# Empieza con los ajustes de una alfa: deben pasar solos a la carpeta actual.
ALFA=$XDG_CONFIG_HOME/LumeQuota2/prototipo.conf; mkdir -p "$(dirname "$ALFA")"
printf 'tema=oscuro\nactualizaciones=no\n' >"$ALFA"
abrir
ok "ventanas al inicio" "$(cuantas)" 1
P=$(ventanas); ok "posición inicial" "$(geo "$P")" "1118 8 154 38 "
xprop -id "$P" _NET_WM_STATE _NET_WM_WINDOW_TYPE | cut -c1-200
clic 1190 27
ok "clic abre el panel" "$(cuantas)" 2
for w in $(ventanas); do geo "$w"; echo; done
xdotool mousemove 600 700; espera 0.3
import -window root /salida/oscuro.png
clic 1190 27; ok "otro clic lo cierra" "$(cuantas)" 1

# Arrastre al centro y luego cerca del borde izquierdo.
# La pausa da tiempo a que el gestor de ventanas empiece a estirar.
arrastrar() { xdotool mousemove "$1" "$2" mousedown 1; sleep 0.15; for i in 1 2 3 4 5 6 7 8 9 10; do xdotool mousemove $(($1+($3-$1)*i/10)) $(($2+($4-$2)*i/10)); sleep 0.02; done; sleep 0.2; xdotool mouseup 1; espera; }
arrastrar 1190 27 640 400
ok "arrastre libre" "$(geo "$P")" "568 381 154 38 "
ok "arrastrar no abre el panel" "$(cuantas)" 1
arrastrar 640 400 92 700
ok "imán a la izquierda" "$(geo "$P")" "8 681 154 38 "
clic 80 700
ok "panel encima si no cabe debajo" "$(for w in $(ventanas); do [ "$w" = "$P" ] || geo "$w"; done)" "8 147 336 526 "
import -window root /salida/panel-encima.png
kill $PID; wait $PID 2>/dev/null
ok "posición guardada" "$(tr '\n' ' ' <"$CONF")" "tema=oscuro actualizaciones=no x=8 y=681 "

sed -i 's/oscuro/claro/' "$CONF"
abrir
ok "recuerda la posición" "$(geo "$(ventanas)")" "8 681 154 38 "
clic 80 700; xdotool mousemove 600 100; espera 0.3
import -window root /salida/claro.png
# Ajustes: ícono arriba a la derecha del panel (8,147).
clic 315 177
clic 302 340; ok "interruptor activado" "$(grep actualizaciones "$CONF")" "actualizaciones=si"
clic 302 340; ok "interruptor desactivado" "$(grep actualizaciones "$CONF")" "actualizaciones=no"
# Con red termina en «Al día» o «Versión … disponible»; sin ella, «Sin conexión».
clic 242 398; espera 4; import -window root /salida/ajustes.png
xdotool mousemove 170 500 click --repeat 15 --delay 40 5; espera
import -window root /salida/ajustes-final.png
clic 289 551; ok "botón GitHub" "$(cat /tmp/enlace)" "https://github.com/DennisRom001/LumeQuota"
ok "un solo panel abierto" "$(cuantas)" 2
kill $PID; wait $PID 2>/dev/null

# Panel estirable, vistas y estimación de Cursor.
printf 'tema=oscuro\nactualizaciones=no\nx=8\ny=8\n' >"$CONF"
abrir; P=$(ventanas); clic 80 27
panel() { for w in $(ventanas); do [ "$w" = "$P" ] || geo "$w"; done; }
esquina() { import -window root -crop 1x1+$1+$2 -depth 8 txt:- | grep -oE '#[0-9A-F]{6}'; }
ok "panel compacto" "$(panel)" "8 54 336 526 "
arrastrar 341 577 761 681; ok "estirar por la esquina" "$(panel)" "8 54 756 630 "
espera; fondo=$(esquina 900 750)
for e in "8 54" "763 54" "8 683" "763 683"; do ok "esquina redondeada $e" "$(esquina $e)" "$fondo"; done
arrastrar 762 300 802 300; ok "estirar por la derecha" "$(panel)" "8 54 796 630 "
arrastrar 400 682 400 652; ok "encoger por abajo" "$(panel)" "8 54 796 600 "
clic 170 130; xdotool mousemove 1000 700; espera; import -window root /salida/detalle.png
clic 35 84; clic 80 27
ok "tamaño guardado" "$(grep -E 'ancho|alto' "$CONF" | tr '\n' ' ')" "ancho=796 alto=600 "
clic 80 27; ok "tamaño recordado" "$(panel)" "8 54 796 600 "
xdotool mousemove 1000 700; espera; import -window root /salida/ancho.png
arrastrar 801 651 60 80; ok "no baja del mínimo" "$(panel)" "8 54 336 526 "
# Cursor: escribir un valor no válido, corregirlo y calibrar.
clic 170 520; clic 270 351; xdotool type 140; xdotool key Return; espera
ok "rechaza más de 100" "$(grep -c cursor "$CONF")" 0
xdotool key ctrl+a; xdotool type 45; xdotool key Return; espera
ok "calibración guardada" "$(grep -oE '^cursor=45 0 1 ' "$CONF")" "cursor=45 0 1 "
import -window root /salida/cursor.png
clic 35 84; import -window root /salida/compacto.png
kill $PID; wait $PID 2>/dev/null

# Uso real, con registros inventados.
export CLAUDE_CONFIG_DIR=/tmp/registros MODO=
bash "$(dirname "$0")/registros-sinteticos.sh" "$CLAUDE_CONFIG_DIR"
printf 'tema=oscuro\nactualizaciones=no\nx=8\ny=8\n' >"$CONF"
abrir; P=$(ventanas); clic 80 27
ok "panel con registros" "$(panel)" "8 54 336 284 "
xdotool mousemove 1000 700; espera; import -window root /salida/real.png
clic 170 130; import -window root /salida/real-detalle.png
xdotool mousemove 170 300 click --repeat 15 --delay 40 5; espera
import -window root /salida/real-detalle-final.png
clic 35 84; clic 280 84; clic 250 125; import -window root /salida/real-sesiones.png
kill $PID; wait $PID 2>/dev/null
# Tema claro y detalle en dos columnas.
printf 'tema=claro\nactualizaciones=no\nx=8\ny=8\n' >"$CONF"
abrir; clic 80 27; xdotool mousemove 1000 700; espera; import -window root /salida/real-claro.png
kill $PID; wait $PID 2>/dev/null
printf 'tema=oscuro\nactualizaciones=no\nx=8\ny=8\nancho=796\nalto=600\n' >"$CONF"
abrir; clic 80 27; clic 170 130; xdotool mousemove 1000 700; espera
import -window root /salida/real-ancho.png
kill $PID; wait $PID 2>/dev/null
printf 'tema=oscuro\nactualizaciones=no\nx=8\ny=8\n' >"$CONF"
# Límites y sesión, con programas falsos: Claude con sesión y Codex sin ella.
bash "$(dirname "$0")/programas-falsos.sh" /tmp/falso; touch /tmp/falso/sesion-claude
abrir; P=$(ventanas); espera; clic 80 27; xdotool mousemove 1000 700; espera; import -window root /salida/sin-sesion-codex.png
ok "límites de Claude" "$(panel)" "8 54 336 382 "
ok "anillo rojo desde el 95 %" "$(esquina 34 13)" "#F4776B"
clic 290 288; ok "Codex abre el navegador" "$(cat /tmp/enlace)" "https://auth.openai.com/falso"
import -window root /salida/conectando.png
espera 2.5; xdotool mousemove 1000 700; espera; import -window root /salida/en-vivo.png
ok "Codex conectado y panel más alto" "$(panel)" "8 54 336 480 "
clic 170 300; import -window root /salida/detalle-codex.png
clic 80 27; ok "el tamaño compacto no se guarda" "$(grep -c ancho "$CONF")" 0
kill $PID; wait $PID 2>/dev/null
# Claude sin sesión: la inicia el propio programa en su ventana.
rm /tmp/falso/sesion-claude; abrir; P=$(ventanas); espera; clic 80 27
clic 290 134; [ -f /tmp/falso/sesion-claude ] && r=si || r=no; ok "Claude inicia su sesión" "$r" si
espera 4; xdotool mousemove 1000 700; ok "Claude conectado" "$(panel)" "8 54 336 480 "
import -window root /salida/en-vivo-claude.png
clic 80 27; clic 80 27; clic 170 130; import -window root /salida/detalle-claude.png
kill $PID; wait $PID 2>/dev/null
rm /tmp/falso/claude /tmp/falso/codex
CLAUDE_CONFIG_DIR=/tmp/vacia abrir; clic 80 27; xdotool mousemove 1000 700; espera
import -window root /salida/sin-registros.png
kill $PID; wait $PID 2>/dev/null
[ -s /tmp/err.log ] && { echo "stderr:"; head /tmp/err.log; }
exit $fallos
