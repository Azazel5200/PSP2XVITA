#!/bin/sh
set -eu

SCRIPT_DIR=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
PROJECT_ROOT=$(CDPATH= cd -- "$SCRIPT_DIR/.." && pwd)
EXPECTED_COMMIT="944e556cea317bf112043ba3bf8bc06460647f9b"

if [ -n "${NATIVERES_DEST:-}" ]; then
  case "$NATIVERES_DEST" in
    /*) DESTINATION="$NATIVERES_DEST" ;;
    *) DESTINATION="$PROJECT_ROOT/$NATIVERES_DEST" ;;
  esac
else
  DESTINATION="$PROJECT_ROOT/integrations/nativeres"
fi

if [ ! -f "$DESTINATION/SOURCE_COMMIT" ]; then
  echo "No existe $DESTINATION/SOURCE_COMMIT. Ejecuta primero prepare-nativeres-base.sh." >&2
  exit 1
fi

grep -F "Commit: $EXPECTED_COMMIT" "$DESTINATION/SOURCE_COMMIT" >/dev/null || {
  echo "El snapshot no corresponde al commit esperado: $EXPECTED_COMMIT" >&2
  exit 1
}

REQUIRED="
Cargo.toml
core/Cargo.toml
core/src/lib.rs
vita/Cargo.toml
vita/src/lib.rs
plugin/Cargo.toml
plugin/src/lib.rs
psp/Cargo.toml
psp/src/main.rs
replay/Cargo.toml
replay/src/main.rs
shadercompiler/Cargo.toml
"

for path in $REQUIRED; do
  if [ ! -f "$DESTINATION/$path" ]; then
    echo "Falta el archivo requerido: $DESTINATION/$path" >&2
    exit 1
  fi
done

echo "Snapshot NativeRes válido: $EXPECTED_COMMIT"
echo "Archivos estructurales requeridos: presentes"
