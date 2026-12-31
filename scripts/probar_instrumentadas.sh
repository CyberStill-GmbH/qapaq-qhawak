#!/usr/bin/env bash
# El runner del emulador ejecuta cada línea de `script` con sh -c.
# Un bucle tiene que vivir en un archivo, no en el YAML.
set -euo pipefail
# No hace nada: solo lleva el nombre de paquete de una app conocida, y otra firma.
adb push deteccion/recolector-android/app-sintetica/build/outputs/apk/debug/app-sintetica-debug.apk \
  /data/local/tmp/qhawak-sintetica.apk
for intento in 1 2 3; do
  echo "Instrumentación, pasada ${intento} de 3"
  ./gradlew :android:app:connectedPersonalDebugAndroidTest :android:app:connectedGestionadaDebugAndroidTest
  destino="entregables/informes/pasada-${intento}"
  mkdir -p "$destino"
  if [ -d android/app/build/outputs/androidTest-results/connected ]; then
    cp -a android/app/build/outputs/androidTest-results/connected "$destino/"
  fi
done
