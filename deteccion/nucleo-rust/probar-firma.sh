#!/usr/bin/env bash
# Recorre la vida de un paquete firmado con claves de prueba que se crean aquí y se borran al salir.
set -euo pipefail
cd "$(dirname "$0")"
command -v openssl > /dev/null
mkdir -p target
umask 077
t=$(mktemp -d target/firma.XXXXXX)
trap 'rm -rf "$t"' EXIT
cargo build --quiet --locked -p cli
lab=target/debug/qhawak-lab

paquete() { # versión y vencimiento
  "$lab" compilar ../reglas "$1" publicacion "$t/reglas.json" > /dev/null
  "$lab" indicadores ../firmas "$1" "$t/indicadores.json" > /dev/null
  "$lab" empaquetar "$t/reglas.json" "$t/indicadores.json" 2026-12-26 "$2" "$t/$1.paquete" > /dev/null
}
clave() { # nombre
  openssl genpkey -algorithm ed25519 -out "$t/$1.pem"
  openssl pkey -in "$t/$1.pem" -pubout -outform DER | tail -c 32 > "$t/$1.pub"
}
firmar() { # clave, versión y paquete anterior
  "$lab" mensaje "$t/$2.paquete" "$t/$3" "$t/mensaje"
  openssl pkeyutl -sign -rawin -inkey "$t/$1.pem" -in "$t/mensaje" -out "$t/firma"
  "$lab" sellar "$t/$2.paquete" "$t/$3" "$t/$1.pub" "$t/firma" "$t/$2.$1"
}
incluye=1 # versión del paquete incluido en la app
instalar() { "$lab" instalar "$t/$incluye.paquete" "$1" "$t/telefono" 2027-01-15 "$2" 2>&1 || true; }
abrir() { "$lab" abrir "$t/$incluye.paquete" "$1" "$t/telefono" "${2:-2027-01-15}" 2>&1; }
espera() { # descripción, texto real y esperado
  if [[ $2 != "$3" ]]; then
    echo "FALLO  $1 = «$2», se esperaba «$3»"
    exit 1
  fi
  echo "bien   $1: $2"
}

for version in 1 2 3 4 899 900 901 902; do paquete $version 2027-03-26; done
clave vieja
clave nueva
firmar vieja 2 1.paquete
firmar vieja 3 2.vieja
firmar vieja 4 3.vieja
firmar nueva 4 3.vieja
mkdir "$t/telefono"
vieja=$t/vieja.pub nueva=$t/nueva.pub
incluido='version=1 procedencia=incluido vigencia=vigente guardado_descartado=false marca_sin_comprobar=false version_perdida=ninguna'

# Quien firma: un salto se rechaza antes de crear la firma y otra vez al sellar.
salto='la versión 4 no sigue a la 2: hacen falta dos aprobaciones'
rm -f "$t/mensaje"
espera 'mensaje con salto' "$("$lab" mensaje "$t/4.paquete" "$t/2.vieja" "$t/mensaje" 2>&1 || true)" "$salto"
[[ ! -e $t/mensaje ]]
espera 'sellar con salto' \
  "$("$lab" sellar "$t/4.paquete" "$t/2.vieja" "$vieja" "$t/firma" "$t/malo" 2>&1 || true)" "$salto"
"$lab" excepcion "$t/4.paquete" "$t/2.vieja" "$t/excepcion"
openssl pkeyutl -sign -rawin -inkey "$t/vieja.pem" -in "$t/excepcion" -out "$t/a1"
openssl pkeyutl -sign -rawin -inkey "$t/nueva.pem" -in "$t/excepcion" -out "$t/a2"
espera 'aprobadores sin nombrar' \
  "$("$lab" mensaje "$t/4.paquete" "$t/2.vieja" "$t/mensaje" "$vieja" "$t/a1" "$nueva" "$t/a2" 2>&1 || true)" "$salto"
espera 'versión repetida al firmar' \
  "$("$lab" mensaje "$t/3.paquete" "$t/3.vieja" "$t/mensaje" 2>&1 || true)" 'la versión no es mayor que la anterior'

espera 'sin claves' "$(instalar ninguna "$t/2.vieja")" 'la clave del paquete no es de confianza'
espera 'sin firma' "$(instalar "$vieja" "$t/2.paquete")" 'estructura del paquete no válida'
espera 'clave ajena' "$(instalar "$nueva" "$t/2.vieja")" 'la clave del paquete no es de confianza'
{ head -c 5000 "$t/3.vieja"; printf X; tail -c +5002 "$t/3.vieja"; } > "$t/alterado"
espera 'alterado' "$(instalar "$vieja" "$t/alterado")" 'la firma del paquete no es válida'
espera 'sigue el incluido' "$(abrir "$vieja")" "$incluido"
espera 'instalar el 3' "$(instalar "$vieja" "$t/3.vieja")" 'Instalado el paquete 3'
espera 'versión anterior' "$(instalar "$vieja" "$t/2.vieja")" 'el paquete no es más nuevo que el último aceptado'
espera 'el 3 en uso' "$(abrir "$vieja")" "${incluido/version=1 procedencia=incluido/version=3 procedencia=firmado}"
espera 'vencido, pero en uso' "$(abrir "$vieja" 2027-03-27)" \
  'version=3 procedencia=firmado vigencia=vencido guardado_descartado=false marca_sin_comprobar=false version_perdida=ninguna'
espera 'clave retirada' "$(instalar "$nueva,$vieja:3" "$t/4.vieja")" 'la clave del paquete ya no vale para esa versión'
espera 'clave nueva' "$(instalar "$nueva,$vieja:3" "$t/4.nueva")" 'Instalado el paquete 4'
cp "$t/3.vieja" "$t/telefono/paquete.bin"
espera 'cambiado por uno anterior' "$(abrir "$nueva,$vieja:3")" \
  'version=1 procedencia=incluido vigencia=vigente guardado_descartado=true marca_sin_comprobar=false version_perdida=4'

# Una versión demasiado alta, firmada por error porque se dio un paquete anterior equivocado. Dos formas de salir.
firmar vieja 900 899.paquete
rm -rf "$t/telefono" && mkdir "$t/telefono"
espera 'la 900 por error' "$(instalar "$vieja" "$t/900.vieja")" 'Instalado el paquete 900'
espera 'bloquea la 4' "$(instalar "$vieja" "$t/4.vieja")" 'el paquete no es más nuevo que el último aceptado'
cp -r "$t/telefono" "$t/bloqueado"
incluye=901
firmar vieja 902 901.paquete
espera 'salir con un incluido mayor' "$(instalar "$vieja" "$t/902.vieja")" 'Instalado el paquete 902'
rm -rf "$t/telefono" && mv "$t/bloqueado" "$t/telefono"
incluye=1
espera 'salir con una rotación' "$(instalar "$nueva,$vieja:3" "$t/4.nueva")" 'Instalado el paquete 4'
