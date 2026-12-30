#!/usr/bin/env bash
# Dentro del contenedor: usa el menú de bandeja a través de D-Bus.
set -uo pipefail
BIN=${1:-/target/release/lumequota}
export DISPLAY=:7 HOME=/tmp/casa; mkdir -p "$HOME"
Xvfb :7 -screen 0 1280x800x24 >/dev/null 2>&1 & sleep 0.7
openbox >/dev/null 2>&1 & eval "$(dbus-launch --sh-syntax)"; sleep 0.5
"$BIN" & PID=$!; sleep 1.5
S=$(dbus-send --session --print-reply --dest=org.freedesktop.DBus / org.freedesktop.DBus.ListNames | grep -o 'org.kde.StatusNotifierItem[^"]*')
echo "servicio: $S"
menu() { dbus-send --session --print-reply --dest="$S" /MenuBar com.canonical.dbusmenu.GetLayout int32:0 int32:-1 array:string:label | grep -oE '"(Mostrar|Ocultar|Salir)[^"]*"' | tr '\n' ' '; echo "| ventanas: $(xdotool search --onlyvisible --class lumequota 2>/dev/null | wc -l)"; }
pulsar() { dbus-send --session --print-reply --dest="$S" /MenuBar com.canonical.dbusmenu.Event int32:"$1" string:clicked variant:string: uint32:0 >/dev/null; sleep 0.7; }
menu
for id in 1 2 1 2; do pulsar $id; echo -n "tras $id: "; menu; done
pulsar 4; if kill -0 $PID 2>/dev/null; then echo "FALLO: Salir no termina"; exit 1; else wait $PID; echo "Salir termina con código $?"; fi
