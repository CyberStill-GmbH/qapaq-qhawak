#!/usr/bin/env bash
set -euo pipefail
VERSION="8.30.1"
ARCHIVO="gitleaks_${VERSION}_linux_x64.tar.gz"
SHA256="551f6fc83ea457d62a0d98237cbad105af8d557003051f41f3e7ca7b3f2470eb"
TMP="$(mktemp -d)"
trap 'rm -rf "$TMP"' EXIT
curl -fsSL -o "$TMP/$ARCHIVO" "https://github.com/gitleaks/gitleaks/releases/download/v${VERSION}/${ARCHIVO}"
echo "${SHA256}  $TMP/$ARCHIVO" | sha256sum -c -
tar -xzf "$TMP/$ARCHIVO" -C "$TMP" gitleaks
INFORME="$TMP/informe.json"
set +e
"$TMP/gitleaks" detect --source . --log-opts='--all -m --full-history' --redact --no-banner --report-format json --report-path "$INFORME"
codigo=$?
set -e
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
