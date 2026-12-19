#!/usr/bin/env bash
# Usa las APK del mismo build para no instalar Gradle ni NDK en el runner del AVD.
set -euo pipefail

app=${1:?falta la APK de la app}
pruebas=${2:?falta la APK de pruebas}
informe=${3:?falta el destino del informe}

mkdir -p "$(dirname "$informe")"
[[ -s "$app" && -s "$pruebas" ]]
adb install -r -t "$app" | tee "$informe"
adb install -r -t "$pruebas" | tee -a "$informe"
adb shell am instrument -w -r pe.qapaq.qhawak.test/androidx.test.runner.AndroidJUnitRunner 2>&1 \
    | tr -d '\r' | tee -a "$informe"

# am puede salir con 0 aunque JUnit falle o no ejecute ninguna prueba.
if grep -Eq 'FAILURES!!!|^INSTRUMENTATION_(FAILED|ABORTED):' "$informe" \
    || ! grep -Eq '^OK \([1-9][0-9]* tests?\)$' "$informe" \
    || ! grep -Fxq 'INSTRUMENTATION_CODE: -1' "$informe"; then
    echo "Las pruebas instrumentadas no terminaron correctamente." >&2
    exit 1
fi
