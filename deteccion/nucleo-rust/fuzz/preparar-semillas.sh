#!/usr/bin/env bash
# Crea las semillas a partir de los ejemplos del contrato y de las reglas sintéticas.
set -euo pipefail
cd "$(dirname "$0")"
mkdir -p corpus/{observaciones,linea_base,paquete_reglas,reglas_yaml,indicadores,indicadores_yaml,paquete_firmado,casos,cache,apk,apk_dentro}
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
SEMILLAS="$PWD/fuzz/corpus" cargo test --quiet --locked -p analisis-apk --test semillas -- --ignored
cargo run --quiet --locked -p cli -- compilar crates/reglas/tests/datos 1 laboratorio fuzz/corpus/paquete_reglas/semilla.json
cargo run --quiet --locked -p cli -- indicadores crates/firmas/tests/datos 1 fuzz/corpus/indicadores/semilla.json
rm -f fuzz/corpus/linea_base/semilla.json
cargo run --quiet --locked -p cli -- evaluar fuzz/corpus/paquete_reglas/semilla.json \
  fuzz/corpus/indicadores/semilla.json 2026-12-26 \
  --linea-base fuzz/corpus/linea_base/semilla.json ../contratos/v1/ejemplos/validos/app-*.json > /dev/null
# Esta recuerda quién instaló la app.
rm -f fuzz/corpus/linea_base/iniciadores.json
cargo run --quiet --locked -p cli -- evaluar fuzz/corpus/paquete_reglas/semilla.json \
  fuzz/corpus/indicadores/semilla.json 2026-12-26 \
  --linea-base fuzz/corpus/linea_base/iniciadores.json ../contratos/v1/ejemplos/recolector/app-completa.json > /dev/null
grep -q iniciadores fuzz/corpus/linea_base/iniciadores.json
# El 1 inicial pide firmarlo con la clave de la prueba.
cargo run --quiet --locked -p cli -- empaquetar fuzz/corpus/paquete_reglas/semilla.json \
  fuzz/corpus/indicadores/semilla.json 2026-12-26 2027-03-26 fuzz/corpus/paquete > /dev/null
{ printf '\001'; cat fuzz/corpus/paquete; } > fuzz/corpus/paquete_firmado/entero
{ printf '\001'; printf '%s\n' '{"formato":1,"version":7,"emitido":"2026-12-26","vence":"2027-03-26","bytes_reglas":0,"bytes_indicadores":0}'; } \
  > fuzz/corpus/paquete_firmado/minimo
rm fuzz/corpus/paquete
printf '%s\n' '{"contrato":1,"tipo":"casos_respuesta","casos":[{"paquete":"a.troyano","abierto":"2026-12-26","actualizado":"2026-12-26","ruta":"troyano","troyano":true,"hechos":["cortar_conexion"],"cierre":null,"retirada":false,"accesos_sin_comprobar":false,"intentos":0,"evidencia":{"fecha":"2026-12-26","version_codigo":7,"certificados_sha256":null,"instalador":"pe.ejemplo.tienda","origen":"otro","declarados":{"si":["sms"],"no":[]},"concedidos":{"si":[],"no":["sms"]},"reglas":[{"id":"TRO-01","version":2}]},"visto":{"version_codigo":8,"certificados_sha256":null,"declarados":{"si":["sms"],"no":[]},"concedidos":{"si":[],"no":["sms"]},"reglas":[{"id":"TRO-01","version":2}],"detras":["ACC-03"]}}]}' \
  > fuzz/corpus/casos/troyano
printf '%s\n' '{"contrato":1,"tipo":"analisis_guardados","apps":[{"paquete":"a.b","version":7,"actualizada":1796083200,"certificados_sha256":["0101010101010101010101010101010101010101010101010101010101010101"],"archivos_sha256":"0202020202020202020202020202020202020202020202020202020202020202","limites":[1,2,3,4,5,6,7,8,9,10],"version_reglas":1,"version_indicadores":1,"version_motor":1,"dia":"2026-12-26","analisis":{"motivos":["memoria"],"piezas":[null,0],"anomalias":["dex_malformado"],"particularidades":[],"incrustados":[{"pieza":null,"ruta":"assets/x","tipo":"apk","paquete":"a.dentro","tamano":7,"sha256":"0303030303030303030303030303030303030303030303030303030303030303"}],"vistas":[["sms","metodo"]],"opaco":["reflexion"],"diferencias":[],"datos_cifrados":false}}]}' \
  > fuzz/corpus/cache/semilla
