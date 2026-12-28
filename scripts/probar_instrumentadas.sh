#!/usr/bin/env bash
# El runner del emulador ejecuta cada línea de `script` con sh -c.
# Un bucle tiene que vivir en un archivo, no en el YAML.
set -euo pipefail
for intento in 1 2 3; do
  echo "Instrumentación, pasada ${intento} de 3"
  ./gradlew :android:app:connectedPersonalDebugAndroidTest :android:app:connectedGestionadaDebugAndroidTest
  destino="entregables/informes/pasada-${intento}"
  mkdir -p "$destino"
  if [ -d android/app/build/outputs/androidTest-results/connected ]; then
    cp -a android/app/build/outputs/androidTest-results/connected "$destino/"
  fi
done
