#!/usr/bin/env bash
# Dentro del contenedor: RAM, CPU, hilos e hijos en reposo. Cifras de Linux.
set -uo pipefail
BIN=${1:-/target/release/lumequota}; SEG=${2:-10}
export DISPLAY=:7 HOME=/tmp/casa XDG_CONFIG_HOME=/tmp/casa/.config
mkdir -p "$HOME"
Xvfb :7 -screen 0 1280x800x24 >/dev/null 2>&1 & sleep 0.7
openbox >/dev/null 2>&1 & picom --backend xrender >/dev/null 2>&1 &
eval "$(dbus-launch --sh-syntax)"; sleep 0.7
echo "fuentes del sistema: $(fc-list | wc -l)"
"$BIN" ${MODO---ejemplo} 2>/dev/null & PID=$!
tics() { awk '{print $14+$15}' /proc/$PID/stat; }
medir() {
  local a b; a=$(tics); sleep "$SEG"; b=$(tics)
  awk -v n="$1" -v t="$((b-a))" -v s="$SEG" -v hz="$(getconf CLK_TCK)" \
    -v hilos="$(ls /proc/$PID/task | wc -l)" -v hijos="$(pgrep -cP $PID)" \
    '/^(Rss|Pss|Private_Clean|Private_Dirty):/{v[$1]=$2/1024} END{printf "%-22s RSS %5.1f  PSS %5.1f  privada %5.1f MB  CPU %.2f %%  hilos %d  hijos %d\n",n,v["Rss:"],v["Pss:"],v["Private_Clean:"]+v["Private_Dirty:"],100*t/hz/s,hilos,hijos}' /proc/$PID/smaps_rollup
}
clic() { xdotool mousemove 1190 27; sleep 0.1; xdotool click 1; }
sleep 2; echo "CPU de arranque: $(tics) centésimas de segundo"
medir "panel cerrado"
a=$(tics); clic; sleep 1; echo "CPU al abrir el panel: $(($(tics)-a)) centésimas"
medir "panel abierto"
clic; for i in 1 2 3 4 5 6 7 8 9 10; do sleep 0.4; clic; done; sleep 0.4
[ "$(xdotool search --onlyvisible --class lumequota | wc -l)" = 2 ] && { clic; sleep 0.5; }
medir "cerrado tras 5 usos"
grep VmHWM /proc/$PID/status
kill $PID
