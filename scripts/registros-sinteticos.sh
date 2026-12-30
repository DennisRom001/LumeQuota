#!/usr/bin/env bash
# Crea registros inventados con el formato de Claude Code, para pruebas y capturas.
#   scripts/registros-sinteticos.sh <carpeta> [respuestas] [bytes de relleno]
set -euo pipefail
raiz=$1/projects; n=${2:-600}; relleno=${3:-200}
ahora=$(date +%s)
escribir() { # carpeta sesión título ruta modelo desfase
  mkdir -p "$raiz/$1"
  awk -v n="$n" -v m="$5" -v cwd="$4" -v s="$2" -v titulo="$3" -v ahora="$ahora" -v d="$6" -v r="$relleno" '
    BEGIN {
      x = "x"; while (length(x) < r) x = x x; x = substr(x, 1, r)
      printf "{\"type\":\"custom-title\",\"customTitle\":\"%s\",\"sessionId\":\"%s\"}\n", titulo, s
      for (i = n; i > 0; i--) {
        t = ahora - d - int((i - 1) * 28 * 86400 / n)
        # Días con más y menos uso, para que el gráfico no salga plano.
        k = 0.3 + (int((i - 1) * 28 / n) * 7 % 11) / 9
        printf "{\"type\":\"assistant\",\"timestamp\":\"%s\",\"cwd\":\"%s\",\"requestId\":\"r%s%d\",\"message\":{\"id\":\"m%s%d\",\"model\":\"%s\",\"content\":[{\"type\":\"text\",\"text\":\"%s\"}],\"usage\":{\"input_tokens\":900,\"cache_read_input_tokens\":%d,\"cache_creation_input_tokens\":2100,\"cache_creation\":{\"ephemeral_5m_input_tokens\":2100,\"ephemeral_1h_input_tokens\":0},\"output_tokens\":%d,\"speed\":\"standard\"}}}\n", \
          strftime("%Y-%m-%dT%H:%M:%S.000Z", t, 1), cwd, s, i, s, i, m, x, (20000 + (i * 7919) % 60000) * k, (300 + (i * 104729) % 1500) * k
      }
    }' >"$raiz/$1/$2.jsonl"
}
escribir -home-demo-tienda-web s1 "Corregir el total del carrito" /home/demo/tienda-web claude-opus-5-6 240
escribir -home-demo-tienda-web s2 "Añadir pruebas al proceso de pago" /home/demo/tienda-web claude-sonnet-5-6 5700
escribir -home-demo-api-inventario s3 "Paginar el listado de productos" /home/demo/api-inventario claude-haiku-5-5 12600
