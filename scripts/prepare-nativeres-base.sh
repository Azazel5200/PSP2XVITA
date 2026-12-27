#!/bin/sh
set -eu

REPOSITORY_URL="https://github.com/Divi-0/adrenaline-native-res.git"
REFERENCE_COMMIT="944e556cea317bf112043ba3bf8bc06460647f9b"
SCRIPT_DIR=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
PROJECT_ROOT=$(CDPATH= cd -- "$SCRIPT_DIR/.." && pwd)

if [ -n "${NATIVERES_DEST:-}" ]; then
  case "$NATIVERES_DEST" in
    /*) DESTINATION="$NATIVERES_DEST" ;;
    *) DESTINATION="$PROJECT_ROOT/$NATIVERES_DEST" ;;
  esac
else
  DESTINATION="$PROJECT_ROOT/integrations/nativeres"
fi

MODE="${1:-}"

case "$MODE" in
  ""|--replace)
    ;;
  *)
    echo "Uso: $0 [--replace]" >&2
    exit 2
    ;;
esac

if [ -e "$DESTINATION" ] && [ "$MODE" != "--replace" ]; then
  echo "Ya existe $DESTINATION. Usa --replace solo si deseas reemplazar ese snapshot." >&2
  exit 1
fi

if [ "$MODE" = "--replace" ] && [ -e "$DESTINATION" ]; then
  rm -rf "$DESTINATION"
fi

TEMP_ROOT=$(mktemp -d)
trap 'rm -rf "$TEMP_ROOT"' EXIT INT TERM

SOURCE="$TEMP_ROOT/source"
mkdir -p "$SOURCE"
git -C "$SOURCE" init -q
git -C "$SOURCE" remote add origin "$REPOSITORY_URL"
git -C "$SOURCE" fetch --quiet --depth=1 origin "$REFERENCE_COMMIT"
git -C "$SOURCE" checkout --quiet --detach "$REFERENCE_COMMIT"

mkdir -p "$(dirname "$DESTINATION")"
mkdir -p "$DESTINATION"
git -C "$SOURCE" archive --format=tar "$REFERENCE_COMMIT" | tar -xf - -C "$DESTINATION"

cat > "$DESTINATION/SOURCE_COMMIT" <<EOF
Repository: $REPOSITORY_URL
Commit: $REFERENCE_COMMIT
Imported-by: PSP2XVita
EOF

echo "NativeRes preparado en $DESTINATION"
echo "Commit: $REFERENCE_COMMIT"
