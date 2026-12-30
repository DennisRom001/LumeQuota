#!/usr/bin/env bash
# Ejecuta una orden en el contenedor de desarrollo. Lo compilado queda en un
# volumen de Docker, fuera del repositorio.
#   scripts/dk.sh cargo test
set -euo pipefail
cd "$(dirname "$0")/.."
raiz=$(pwd -W 2>/dev/null || pwd)
export MSYS_NO_PATHCONV=1
exec docker run --rm --init \
  -v "$raiz:/w" -w /w \
  -v lumequota-cargo:/usr/local/cargo/registry \
  -v "lumequota-target${SUFIJO:-}:/target" -e CARGO_TARGET_DIR=/target \
  "${IMAGEN:-lumequota-dev}" "$@"
