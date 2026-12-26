#!/usr/bin/env bash
set -euo pipefail
VERSION="8.30.1"
ARCHIVO="gitleaks_${VERSION}_linux_x64.tar.gz"
SHA256="551f6fc83ea457d62a0d98237cbad105af8d557003051f41f3e7ca7b3f2470eb"
TMP="$(mktemp -d)"
trap 'rm -rf "$TMP"' EXIT
git fetch --prune origin '+refs/heads/*:refs/remotes/origin/*'
echo "Ramas remotas:"
git for-each-ref --format='%(refname:short)' refs/remotes/origin
REMOTOS="$(git rev-list --remotes=origin --count)"
TODOS="$(git rev-list --all --count)"
FALTAN="$(git rev-list --remotes=origin --not --all --count)"
echo "Commits alcanzables desde origin: ${REMOTOS}"
echo "Commits alcanzables desde todas las refs: ${TODOS}"
if [[ "$FALTAN" -ne 0 ]]; then
  echo "Faltan ${FALTAN} commits de las ramas remotas en el historial local"
  exit 1
fi
if [[ "$TODOS" -lt "$REMOTOS" ]]; then
  echo "El historial local no contiene todos los commits de las ramas remotas"
  exit 1
fi
curl -fsSL -o "$TMP/$ARCHIVO" "https://github.com/gitleaks/gitleaks/releases/download/v${VERSION}/${ARCHIVO}"
echo "${SHA256}  $TMP/$ARCHIVO" | sha256sum -c -
tar -xzf "$TMP/$ARCHIVO" -C "$TMP" gitleaks
INFORME="$TMP/informe.json"
REGISTRO="$TMP/gitleaks.log"
set +e
"$TMP/gitleaks" detect --source . --log-opts='--all -m --full-history' --redact --no-banner --report-format json --report-path "$INFORME" >"$REGISTRO" 2>&1
codigo=$?
set -e
cat "$REGISTRO"
ESCANEADOS="$(sed 's/\x1b\[[0-9;]*m//g' "$REGISTRO" | sed -n 's/.* \([0-9][0-9]*\) commits scanned\./\1/p' | tail -n 1)"
if [[ -z "$ESCANEADOS" ]]; then
  echo "Gitleaks no informó cuántos commits recorrió"
  exit 1
fi
echo "Gitleaks recorrió ${ESCANEADOS} commits"
if [[ "$ESCANEADOS" -ne "$TODOS" ]]; then
  echo "Gitleaks no recorrió todos los commits del historial local"
  exit 1
fi
if [[ "$ESCANEADOS" -lt "$REMOTOS" ]]; then
  echo "Gitleaks no recorrió todos los commits de las ramas remotas"
  exit 1
fi
if [[ "$codigo" -eq 0 ]]; then
  echo "Gitleaks ${VERSION}: sin hallazgos en el historial"
  exit 0
fi
echo "Gitleaks encontró posibles secretos. No se imprime el valor."
python3 - "$INFORME" <<'PY'
import json, sys
from pathlib import Path
ruta = Path(sys.argv[1])
datos = json.loads(ruta.read_text() or "[]")
print(f"hallazgos: {len(datos)}")
for item in datos:
    print(item.get("RuleID"), item.get("File"), item.get("StartLine"), (item.get("Commit") or "")[:12])
PY
exit 1
