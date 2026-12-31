#!/usr/bin/env bash
# Vuelve a generar el paquete de reglas que lleva la app y comprueba que nadie lo cambió a mano.
# Al cambiar las reglas, los indicadores o las fechas, se copia el resultado y se actualiza la huella.
set -euo pipefail
cd "$(dirname "$0")/../deteccion/nucleo-rust"
destino=../../nucleo/crates/puente-ffi/reglas
salida=$(mktemp -d)
trap 'rm -rf "$salida"' EXIT
lab() { cargo run --quiet --locked -p cli -- "$@"; }
lab compilar ../reglas 1 publicacion "$salida/reglas.json"
lab indicadores ../firmas 1 "$salida/indicadores.json"
lab empaquetar "$salida/reglas.json" "$salida/indicadores.json" 2026-12-30 2027-06-30 "$salida/incluido.qhawak"
cmp "$salida/incluido.qhawak" "$destino/incluido.qhawak"
test "$(sha256sum < "$destino/incluido.qhawak" | cut -d' ' -f1)" = "$(tr -d '\r\n' < "$destino/incluido.sha256")"
echo "Las reglas incluidas son las del repositorio"
