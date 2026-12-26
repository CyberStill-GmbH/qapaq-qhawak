#!/usr/bin/env bash
# Comprueba el recolector en un emulador recién creado, con una app sintética que no hace nada.
# Uso: comprobar-en-emulador.sh <carpeta con los APK y qhawak-lab> <carpeta de resultados>
# Cambia ajustes del dispositivo. Por eso se niega a ejecutarse en un teléfono.
set -euo pipefail

apks=$1
resultados=$2
mkdir -p "$resultados"
lab=pe.qapaq.qhawak.laboratorio
app=pe.qapaq.qhawak.sintetica
medicion=$resultados/medicion.jsonl
fallos=0

if [[ $(adb shell getprop ro.kernel.qemu | tr -d '\r') != 1 && $(adb shell getprop ro.boot.qemu | tr -d '\r') != 1 ]]; then
    echo 'Esto no es un emulador'
    exit 1
fi
api=$(adb shell getprop ro.build.version.sdk | tr -d '\r')

exportar() {
    adb shell am instrument -w -e paquetes "$app,com.android.settings" "$lab/.ExportarMedicion" > "$resultados/salida.txt"
    adb exec-out run-as "$lab" cat files/medicion.jsonl > "$medicion"
}
senal() { # paquete, o «dispositivo», y señal
    jq -r --arg p "$1" --arg s "$2" \
        'select((.paquete // "dispositivo") == $p) | .senales[]? | select(.senal == $s) | [.estado, .motivo // empty] | join(":")' \
        "$medicion"
}
dato() { # paquete y campo
    jq -r --arg p "$1" --arg c "$2" 'select(.paquete == $p) | .[$c] | [.estado, .motivo // empty, (.valor // empty | if type == "array" then join(",") else tostring end)] | join(":")' "$medicion"
}
espera() { # descripción, valor real y valores admitidos
    local que=$1 real=$2 admitido
    shift 2
    for admitido in "$@"; do
        if [[ $real == "$admitido" ]]; then
            echo "bien   $que = $real"
            return
        fi
    done
    echo "FALLO  $que = «$real», se esperaba: $*"
    fallos=$((fallos + 1))
}
acceso() { # nombre y estados esperados de declarado, concedido y activo
    espera "$1.declarado" "$(senal $app "$1.declarado")" "$2"
    espera "$1.concedido" "$(senal $app "$1.concedido")" "$3"
    espera "$1.activo" "$(senal $app "$1.activo")" "$4"
}
esperar_activo() { # Android enlaza los servicios al cabo de un rato
    for _ in $(seq 15); do
        exportar
        [[ $(senal $app "$1.activo") == presente ]] && return
        sleep 2
    done
}
restringido=no_comprobable:restringido_por_sistema
version=no_comprobable:version_android
if ((api >= 30)); then moderno=si; else moderno=no; fi
# Quién consta como iniciador de lo instalado por ADB: el sistema no lo guarda hasta Android 14.
if ((api >= 34)); then
    iniciador=presente:com.android.shell
elif ((api >= 30)); then
    iniciador=ausente
else
    iniciador=$version
fi

adb install -t -r "$apks/laboratorio-debug.apk"
adb install -t -r "$apks/app-sintetica-debug.apk"

echo '== Recién instalada, sin conceder nada'
exportar
cat "$resultados/salida.txt"
for a in accesibilidad notificaciones administrador contactos sms; do acceso $a presente ausente ausente; done
acceso camara ausente ausente ausente
acceso vpn ausente ausente ausente
if [[ $moderno == si ]]; then acceso superposicion presente ausente ausente; else acceso superposicion presente $version $version; fi
espera iniciador "$(dato $app iniciador)" "$iniciador"
espera iniciador_del_sistema "$(senal $app app.iniciador_del_sistema)" "${iniciador%:com.android.shell}"
espera instalador "$(dato $app instalador)" ausente
espera version_codigo "$(dato $app version_codigo)" presente:7
espera etiqueta "$(dato $app etiqueta)" 'presente:Sintética «ñ»'
espera certificado "$(dato $app certificados_sha256)" "presente:$(cat "$apks/certificado-sha256.txt")"
espera sin_icono "$(senal $app app.sin_icono_visible)" presente
espera del_sistema "$(senal $app app.app_del_sistema)" ausente
espera mdm "$(senal $app app.gestionada_por_mdm)" ausente
espera arranque "$(senal $app app.arranque_automatico)" presente
espera bateria "$(senal $app app.exenta_de_bateria)" ausente
espera nfc "$(senal $app app.emula_tarjeta_nfc)" ausente
espera primer_plano "$(senal $app app.servicio_en_primer_plano)" ausente
espera ajustes.sin_icono "$(senal com.android.settings app.sin_icono_visible)" ausente
espera ajustes.del_sistema "$(senal com.android.settings app.app_del_sistema)" presente
espera nivel_api "$(jq -r 'select(.tipo == "observacion_dispositivo") | .nivel_api' "$medicion")" "$api"
espera entorno "$(jq -r 'select(.tipo == "medicion") | .entorno' "$medicion")" emulador
espera inventario_completo "$(jq -r 'select(.tipo == "medicion") | .inventario_completo' "$medicion")" true
if ((api >= 37)); then usb=$restringido; else usb=presente; fi
espera depuracion_usb "$(senal dispositivo dispositivo.depuracion_usb)" $usb
espera sin_bloqueo "$(senal dispositivo dispositivo.sin_bloqueo_pantalla)" presente
espera vpn_en_red "$(senal dispositivo dispositivo.vpn_en_red_activa)" ausente $restringido
if [[ $moderno == si ]]; then
    espera depuracion_inalambrica "$(senal dispositivo dispositivo.depuracion_inalambrica)" ausente $restringido
else
    espera depuracion_inalambrica "$(senal dispositivo dispositivo.depuracion_inalambrica)" $version
fi
espera opciones_desarrollador "$(senal dispositivo dispositivo.opciones_desarrollador)" presente ausente $restringido
espera root "$(senal dispositivo dispositivo.indicios_root)" presente $restringido
exportadas=$(jq -r 'select(.tipo == "medicion") | .exportadas' "$medicion")
espera 'líneas exportadas' "$(wc -l < "$medicion")" $((exportadas + 2))
cp "$medicion" "$resultados/medicion-sin-accesos.jsonl"

echo '== Con todos los accesos'
adb shell settings put secure enabled_accessibility_services $app/.Accesibilidad
adb shell settings put secure accessibility_enabled 1
# Desde Android 9 el ajuste es un reflejo que el sistema reescribe: hay que pedírselo a él.
if ((api >= 28)); then
    adb shell cmd notification allow_listener $app/$app.Notificaciones
else
    adb shell settings put secure enabled_notification_listeners $app/$app.Notificaciones
fi
adb shell dpm set-active-admin $app/.Administrador
adb shell pm grant $app android.permission.READ_SMS
adb shell appops set $app SYSTEM_ALERT_WINDOW allow
adb shell dumpsys deviceidle whitelist +$app
esperar_activo accesibilidad
for a in accesibilidad notificaciones administrador; do acceso $a presente presente presente; done
acceso sms presente presente $restringido
if [[ $moderno == si ]]; then
    acceso superposicion presente presente $restringido
else
    acceso superposicion presente $version $version
fi
espera bateria "$(senal $app app.exenta_de_bateria)" presente
"$apks/qhawak-lab" medir "$apks/reglas.json" "$apks/indicadores.json" 2026-12-26 "$medicion" | tee "$resultados/reglas.txt"
# Sin iniciador, el origen no se puede comprobar y las reglas que lo usan quedan pendientes.
if ((api >= 34)); then estado=hallazgo; else estado=pendiente; fi
espera TRO-01 "$(grep -c "^TRO-01"$'\t'"$estado"$'\t'"$app\$" "$resultados/reglas.txt")" 1
espera ESP-02 "$(grep -c "^ESP-02"$'\t'"$estado"$'\t'"$app\$" "$resultados/reglas.txt")" 1
cp "$medicion" "$resultados/medicion-con-accesos.jsonl"

echo '== Servicio de accesibilidad que no declara su tipo de respuesta'
adb shell settings put secure enabled_accessibility_services $app/.AccesibilidadSinTipo
sleep 5
exportar
acceso accesibilidad presente presente presente

echo '== Accesos retirados'
adb shell settings delete secure enabled_accessibility_services
if ((api >= 28)); then
    adb shell cmd notification disallow_listener $app/$app.Notificaciones
else
    adb shell settings delete secure enabled_notification_listeners
fi
adb shell appops set $app SYSTEM_ALERT_WINDOW deny
sleep 3
exportar
acceso accesibilidad presente ausente ausente
acceso notificaciones presente ausente ausente
[[ $moderno == no ]] || acceso superposicion presente ausente ausente

echo '== Instalador falseado con ADB'
adb install -t -r -i com.android.settings "$apks/app-sintetica-debug.apk"
exportar
espera instalador "$(dato $app instalador)" presente:com.android.settings
[[ $moderno == no ]] || espera iniciador "$(dato $app iniciador)" "$iniciador"

echo '== Dueña del dispositivo'
if adb shell dpm set-device-owner $app/.Administrador; then
    exportar
    espera mdm "$(senal $app app.gestionada_por_mdm)" presente
    if [[ $moderno == si ]]; then otra=$restringido; else otra=$version; fi
    espera ajustes.mdm "$(senal com.android.settings app.gestionada_por_mdm)" $otra
else
    echo 'FALLO  no se pudo nombrar dueña del dispositivo'
    fallos=$((fallos + 1))
fi

echo '== Línea base'
adb install -t -r "$apks/android-debug-androidTest.apk"
adb shell am instrument -w pe.qapaq.qhawak.deteccion.recolector.android.test/androidx.test.runner.AndroidJUnitRunner \
    | tee "$resultados/linea-base.txt"
espera 'pruebas de la línea base' "$(grep -c '^OK (1 test)' "$resultados/linea-base.txt")" 1

echo "$fallos fallos en API $api"
((fallos == 0))
