#!/usr/bin/env bash
# Crea un `claude` y un `codex` falsos que contestan como los de verdad, para
# probar los límites y el inicio de sesión sin cuentas.
#   scripts/programas-falsos.sh <carpeta>
# La sesión de cada uno es el archivo <carpeta>/sesion-claude o sesion-codex.
set -euo pipefail
mkdir -p "$1"; cd "$1"; aqui=$(pwd)
cat >claude <<FIN
#!/bin/sh
sesion=$aqui/sesion-claude
case "\$1 \$2" in
  "auth login") touch "\$sesion"; exit 0 ;;
  "auth status") [ -f "\$sesion" ]; exit ;;
esac
while read -r linea; do
  case "\$linea" in
    *get_usage*)
      if [ -f "\$sesion" ]; then
        cinco=\$(date -u -d '+2 hours' +%Y-%m-%dT%H:%M:%S.5+00:00); siete=\$(date -u -d '+3 days' +%Y-%m-%dT%H:%M:%S.5+00:00)
        r='"subscription_type":"max","rate_limits_available":true,"rate_limits":{"five_hour":{"utilization":${USO_CLAUDE:-97},"resets_at":"'\$cinco'"},"seven_day":{"utilization":23,"resets_at":"'\$siete'"}}'
      else
        r='"subscription_type":null,"rate_limits_available":false,"rate_limits":null'
      fi
      echo '{"type":"control_response","response":{"subtype":"success","request_id":"uso","response":{'"\$r"'}}}' ;;
  esac
done
FIN
cat >codex <<FIN
#!/bin/sh
sesion=$aqui/sesion-codex
while read -r linea; do
  case "\$linea" in
    *'"method":"initialize"'*) echo '{"id":"initialize","result":{}}' ;;
    *'"method":"account/read"'*)
      if [ -f "\$sesion" ]; then c='{"type":"chatgpt","planType":"plus"}'; else c=null; fi
      echo '{"id":"account/read","result":{"account":'\$c'}}' ;;
    *'"method":"account/rateLimits/read"'*)
      echo '{"id":"account/rateLimits/read","result":{"rateLimits":{"planType":"plus","primary":{"usedPercent":42,"windowDurationMins":300,"resetsAt":'\$((\$(date +%s) + 9000))'},"secondary":{"usedPercent":61,"windowDurationMins":10080,"resetsAt":'\$((\$(date +%s) + 200000))'}}}}' ;;
    *'"method":"account/login/start"'*)
      echo '{"id":"account/login/start","result":{"type":"chatgpt","loginId":"L1","authUrl":"https://auth.openai.com/falso"}}'
      sleep 1.5; touch "\$sesion"
      echo '{"method":"account/login/completed","params":{"loginId":"L1","success":true,"error":null}}' ;;
  esac
done
FIN
printf '#!/bin/sh\nshift\nexec "$@"\n' >x-terminal-emulator
chmod +x claude codex x-terminal-emulator
