#!/usr/bin/env bash
set -euo pipefail
salida="$(mktemp)"
if ./gradlew :android:app:assembleGestionadaRelease --offline >"$salida" 2>&1; then
  echo "assembleGestionadaRelease no debe existir mientras la variante siga bloqueada"
  cat "$salida"
  exit 1
fi
if ! grep -F "assembleGestionadaRelease" "$salida" >/dev/null; then
  echo "El fallo no nombra assembleGestionadaRelease"
  cat "$salida"
  exit 1
fi
if ! grep -E "not found|Cannot locate tasks" "$salida" >/dev/null; then
  echo "El fallo no demuestra que la tarea no existe"
  cat "$salida"
  exit 1
fi
echo "gestionadaRelease bloqueada:"
grep -E "assembleGestionadaRelease|not found|Cannot locate tasks|BUILD FAILED" "$salida"
