#!/usr/bin/env bash
# Crea las semillas a partir de los ejemplos del contrato y de las reglas sintéticas.
set -euo pipefail
cd "$(dirname "$0")"
mkdir -p corpus/{observaciones,linea_base,paquete_reglas,reglas_yaml,indicadores,indicadores_yaml}
for ejemplo in ../../contratos/v1/ejemplos/*/*.json; do
  # Hay nombres repetidos entre carpetas.
  cp "$ejemplo" "corpus/observaciones/$(basename "$(dirname "$ejemplo")")-$(basename "$ejemplo")"
done
cp ../crates/reglas/tests/datos/*.yaml corpus/reglas_yaml/
cp ../crates/firmas/tests/datos/stalkerware-indicators/ioc.yaml corpus/indicadores_yaml/
{
  printf %s "- {name: Localizador, type: stalkerware, packages: [pe.ejemplo.localizador, pe.ejemplo.localizador.oculto], certificates: [C5C5C5C5C5C5C5C5C5C5C5C5C5C5C5C5C5C5C5C5]}"
  printf '\0'
  cat ../crates/firmas/tests/datos/reclasificacion.yaml
} > corpus/indicadores_yaml/reclasificada
printf %s "- {name: Uno, type: stalkerware, packages: [pe.ejemplo.uno], certificates: [C1C1C1C1C1C1C1C1C1C1C1C1C1C1C1C1C1C1C1C1]}" \
  > corpus/indicadores_yaml/minima.yaml
cd ..
cargo run --quiet --locked -p cli -- compilar crates/reglas/tests/datos 1 laboratorio fuzz/corpus/paquete_reglas/semilla.json
cargo run --quiet --locked -p cli -- indicadores crates/firmas/tests/datos 1 fuzz/corpus/indicadores/semilla.json
rm -f fuzz/corpus/linea_base/semilla.json
cargo run --quiet --locked -p cli -- evaluar fuzz/corpus/paquete_reglas/semilla.json \
  fuzz/corpus/indicadores/semilla.json 2026-12-26 \
  --linea-base fuzz/corpus/linea_base/semilla.json ../contratos/v1/ejemplos/validos/app-*.json > /dev/null
