#!/usr/bin/env bash
# Todas las comprobaciones, en paralelo y cada una con su propio volumen.
set -uo pipefail
cd "$(dirname "$0")/.."
# Antes que nada: dos descargas a la vez en el mismo volumen se estorban.
bash scripts/dk.sh cargo fetch --locked || exit 1
registros=$(mktemp -d)
declare -A orden=(
  [formato]="cargo fmt --check"
  [pruebas]="cargo test --locked -j4"
  [clippy-linux]="cargo clippy --locked -j4 --all-targets -- -D warnings"
  [clippy-windows]="cargo clippy --locked -j4 --target x86_64-pc-windows-msvc -- -D warnings"
  [clippy-macos]="cargo clippy --locked -j4 --target aarch64-apple-darwin -- -D warnings"
  [licencias]="cargo deny --locked check"
)
declare -A pid
for n in "${!orden[@]}"; do
  sufijo=""; [[ $n == clippy-* ]] && sufijo="-$n"
  SUFIJO=$sufijo bash scripts/dk.sh ${orden[$n]} >"$registros/$n" 2>&1 & pid[$n]=$!
done
fallos=0
for n in "${!orden[@]}"; do
  if wait "${pid[$n]}"; then echo "ok     $n"; else echo "FALLO  $n"; tail -n "${LINEAS:-60}" "$registros/$n"; fallos=1; fi
done
grep -h "test result" "$registros/pruebas"
exit $fallos
