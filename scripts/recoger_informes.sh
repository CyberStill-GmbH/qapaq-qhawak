#!/usr/bin/env bash
set -euo pipefail
destino="entregables/informes"
mkdir -p "$destino"
find android -path '*/build/test-results/*' -name '*.xml' -exec cp --parents {} "$destino" \;
find android -path '*/build/outputs/androidTest-results/*' -name '*.xml' -exec cp --parents {} "$destino" \;
find "$destino" -name '*.xml' | sort
