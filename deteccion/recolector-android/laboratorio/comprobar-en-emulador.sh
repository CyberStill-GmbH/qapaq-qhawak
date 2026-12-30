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
# Dice si lo que falló fue el sistema del emulador.
trap 'adb logcat -b crash -d > "$resultados/fallos-del-sistema.txt" 2>&1 || true' EXIT

if [[ $(adb shell getprop ro.kernel.qemu | tr -d '\r') != 1 && $(adb shell getprop ro.boot.qemu | tr -d '\r') != 1 ]]; then
    echo 'Esto no es un emulador'
    exit 1
fi
api=$(adb shell getprop ro.build.version.sdk | tr -d '\r')

exportar() { # opciones de más para la exportación
    adb shell am instrument -w "$@" -e paquetes "$app,com.android.settings,com.google.android.gms,pe.qapaq..raro,pe.qapaq.permisos,pe.qapaq.ficha,pe.qapaq.biblioteca,pe.qapaq.biblioteca_1,pe.qapaq.compartida.a,pe.qapaq.compartida.b,pe.qapaq.larga,pe.qapaq.etiqueta" "$lab/.ExportarMedicion" > "$resultados/salida.txt"
    adb exec-out run-as "$lab" cat files/medicion.jsonl > "$medicion"
}
medida() { # campo de la primera línea
    jq -r --arg c "$1" 'select(.tipo == "medicion") | .[$c]' "$medicion"
}
senal() { # paquete, o «dispositivo», y señal
    jq -r --arg p "$1" --arg s "$2" \
        'select((.paquete // "dispositivo") == $p) | .senales[]? | select(.senal == $s) | [.estado, .motivo // empty] | join(":")' \
        "$medicion"
}
dato() { # paquete y campo
    jq -r --arg p "$1" --arg c "$2" 'select(.paquete == $p) | .[$c] | [.estado, .motivo // empty, (.valor // empty | if type == "array" then join(",") else tostring end)] | join(":")' "$medicion"
}
dato_crudo() { # valor de un campo, también si es falso
    jq -r --arg p "$1" --arg c "$2" 'select(.paquete == $p) | .[$c].valor' "$medicion"
}
propia() { # lo que la app de laboratorio ve de sí misma
    adb shell am instrument -w -e prueba propia -e paquetes $app "$lab/.ExportarMedicion" | grep -o '{.*}' | tee "$resultados/propia-$1.json"
}
servicio() { # orden del servicio y expresión sobre él
    jq -r --arg p "$app" --argjson n "$1" "select(.paquete == \$p) | .accesibilidad_servicios.valor.servicios
        | map(select(.autorizado.estado == \"presente\")) | .[\$n] | $2" "$medicion"
}
configuracion() { # manifiesto o enlazada: capacidades, eventos y apps vigiladas
    servicio 0 ".$1 | if .valor then .valor | [(.capacidades | join(\"+\")), (.eventos | join(\"+\")), (.objetivo.valor | [.tipo, .total, .instaladas.valor] | map(tostring) | join(\"/\"))] | join(\" \") else [.estado, .motivo // empty] | join(\":\") end"
}
capacidad() { # qué puede hacer según el informe: capacidad y nivel
    jq -r --arg c "$1" --arg n "$2" '.apps[0].perfil.capacidades[] | select(.id == $c) | .[$n] | [.estado, .alcance // .motivo // empty] | join(":")' "$resultados/informe-$3.json"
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
autorizar() { # paquete y servicio
    # Android borra del ajuste los servicios que aún no conoce.
    for _ in $(seq 10); do
        sleep 3
        adb shell settings put secure enabled_accessibility_services "$1/$2"
        sleep 2
        [[ $(adb shell settings get secure enabled_accessibility_services) == "$1"* ]] && return
    done
    echo "nota   Android no mantiene autorizada a $1"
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
    iniciador=$restringido
else
    iniciador=$version
fi

# Un emulador recién arrancado a veces reinicia su gestor de paquetes.
for apk in laboratorio-debug app-sintetica-debug; do
    for intento in 1 2 3 4 5; do
        adb install -t -r "$apks/$apk.apk" && break
        ((intento < 5)) || exit 1
        sleep 20
    done
done

adb shell settings put global development_settings_enabled 1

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
espera 's07_r07 habilitada' "$(dato_crudo $app habilitada)" true
ahora=$(adb shell date +%s | tr -d '\r')
instalada_antes=$(dato_crudo $app instalada)
espera 's04_r07 instalada hace menos de una hora' "$((instalada_antes > ahora - 3600 && instalada_antes <= ahora))" 1
espera certificado "$(dato $app certificados_sha256)" "presente:$(cat "$apks/certificado-sha256.txt")"
espera sin_icono "$(senal $app app.sin_icono_visible)" presente
espera del_sistema "$(senal $app app.app_del_sistema)" ausente
espera mdm "$(senal $app app.gestionada_por_mdm)" ausente
espera arranque "$(senal $app app.arranque_automatico)" presente
espera bateria "$(senal $app app.exenta_de_bateria)" ausente
espera nfc "$(senal $app app.emula_tarjeta_nfc)" ausente
espera nfc.categorias "$(jq -r --arg p "$app" 'select(.paquete == $p) | .nfc_detalle.categorias.estado' "$medicion")" ausente
espera 'servicios de accesibilidad' "$(jq -r --arg p "$app" 'select(.paquete == $p) | .accesibilidad_servicios.valor.servicios | length' "$medicion")" 3
echo "nota   NFC de Google: $(jq -c 'select(.paquete == "com.google.android.gms") | .nfc_detalle' "$medicion")"
espera primer_plano "$(senal $app app.servicio_en_primer_plano)" ausente
espera ajustes.sin_icono "$(senal com.android.settings app.sin_icono_visible)" ausente
espera ajustes.del_sistema "$(senal com.android.settings app.app_del_sistema)" presente
espera nivel_api "$(jq -r 'select(.tipo == "observacion_dispositivo") | .nivel_api' "$medicion")" "$api"
espera entorno "$(medida entorno)" emulador
espera inventario_completo "$(medida inventario_completo)" true
usb=presente
espera depuracion_usb "$(senal dispositivo dispositivo.depuracion_usb)" $usb
espera sin_bloqueo "$(senal dispositivo dispositivo.sin_bloqueo_pantalla)" presente
espera vpn_en_red "$(senal dispositivo dispositivo.vpn_en_red_activa)" ausente $restringido
if [[ $moderno == si ]]; then
    espera depuracion_inalambrica "$(senal dispositivo dispositivo.depuracion_inalambrica)" ausente $restringido
else
    espera depuracion_inalambrica "$(senal dispositivo dispositivo.depuracion_inalambrica)" $version
fi
espera opciones_desarrollador "$(senal dispositivo dispositivo.opciones_desarrollador)" $usb
indicios=$(adb shell 'getprop ro.build.tags; ls /system/bin/su /system/xbin/su 2> /dev/null; true')
if [[ $indicios == *test-keys* || $indicios == */su* ]]; then root=presente; else root=$restringido; fi
# La consola ve más que una app: desde Android 12 el «su» del emulador no es visible para el recolector.
if ((api >= 31)); then root=$restringido; fi
espera root "$(senal dispositivo dispositivo.indicios_root)" "$root"
exportadas=$(medida exportadas)
espera 'líneas exportadas' "$(wc -l < "$medicion")" $((exportadas + 2))
espera 'apps sin leer' "$(medida sin_leer)" 0
relevantes=$(jq -r 'select(.tipo == "observacion_app") | .paquete' "$medicion" | wc -l)
espera 'exporta menos de la mitad de las apps' "$((relevantes * 2 < $(medida apps)))" 1
cp "$medicion" "$resultados/medicion-sin-accesos.jsonl"

echo '== Cancelar en cualquier momento y seguir después'
adb shell am instrument -w -e prueba cancelacion "$lab/.ExportarMedicion" | tee "$resultados/cancelacion.txt"
for momento in antes listando leyendo seguir; do
    espera "cancelar: $momento" "$(grep -o "\"$momento\":[a-z]*" "$resultados/cancelacion.txt")" "\"$momento\":true"
done
rapidas=$(sed -n 's/.*"ms":\[\([0-9,]*\)\].*/\1/p' "$resultados/cancelacion.txt" | tr ',' '\n' | awk 'NF && $1 <= 3000' | wc -l)
espera 'cancelar: las tres en menos de 3 s' "$rapidas" 3

echo '== Archivos de las demás apps'
adb shell am instrument -w -e prueba archivos "$lab/.ExportarMedicion" | tee "$resultados/archivos.txt"
espera 's01_r06 la identidad no cambia sola' "$(grep -o '"iguales":[a-z]*' "$resultados/archivos.txt")" '"iguales":true'
legibles=$(sed -n 's/.*"apps":\([0-9]*\),"legibles":\([0-9]*\).*/\1 \2/p' "$resultados/archivos.txt")
espera 's01_r02 casi todas se pueden leer' "$(awk '{ print ($2 >= $1 * 0.9) }' <<< "$legibles")" 1
# Apps reales de Android, para ver si el analizador llama raro a algo normal. No salen del ejecutor.
mkdir -p apks-del-sistema
adb shell pm list packages -f -s | tr -d '\r' | sed -n 's/^package:\(.*\.apk\)=.*/\1/p' | sort | awk 'NR % 5 == 0' | head -n 30 > "$resultados/analizadas.txt"
while read -r ruta; do
    adb pull "$ruta" "apks-del-sistema/$(basename "$ruta")" > /dev/null < /dev/null || true
done < "$resultados/analizadas.txt"
"$apks/qhawak-lab" medir-apk apks-del-sistema | tee "$resultados/analisis-apk.txt"
rm -r apks-del-sistema

echo '== Lo que ve de sí misma'
espera 's07_r11 sin accesibilidad ajena' "$(propia sin)" \
    '{"depurable":"presente","depurador":"ausente","certificados":"presente","ventana":"no_comprobable","en_marcha":false,"autorizada":false}'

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
espera 's07_r13 accesibilidad ajena' "$(propia con | jq -c '[.en_marcha, .autorizada]')" '[true,true]'
declarada='leer_ventana+gestos ventana concretas/2/1'
espera 's03_r09 sin cambio de clave' "$(dato $app certificados_anteriores_sha256)" ausente
espera 's02_r06 declarada' "$(configuracion manifiesto)" "$declarada"
espera 's02_r06 en marcha' "$(configuracion enlazada)" "$declarada"
if ((api >= 31)); then herramienta=ausente; else herramienta=no_comprobable; fi
espera 's02_r06 herramienta' "$(servicio 0 .manifiesto.valor.herramienta.estado)" $herramienta
"$apks/qhawak-lab" medir "$apks/reglas.json" "$apks/indicadores.json" 2026-12-26 "$medicion" | tee "$resultados/reglas.txt"
# Sin iniciador, el origen no se puede comprobar y las reglas que lo usan quedan pendientes.
if ((api >= 34)); then estado=hallazgo; else estado=pendiente; fi
regla() { # regla, estado y paquete: cuántas veces sale en la última evaluación
    grep -c "^$1"$'\t'"$2"$'\t'"$3\$" "$resultados/reglas.txt" || true
}
espera TRO-01 "$(regla TRO-01 $estado $app)" 1
espera ESP-02 "$(regla ESP-02 $estado $app)" 1
espera 'TRO-02 no duplica TRO-01' "$(regla TRO-02 hallazgo $app)" 0
# Lo instalado por ADB no se queda solo en pendiente.
if ((api >= 34)); then por_revisar=0; else por_revisar=1; fi
espera ACC-02 "$(regla ACC-02 hallazgo $app)" $por_revisar
espera 'ACC-03 no duplica las más graves' "$(regla ACC-03 hallazgo $app)" 0
cp "$medicion" "$resultados/medicion-con-accesos.jsonl"

echo '== Se desinstala la app que la instaló'
adb install -t -r "$apks/compartida-a.apk"
adb install -t -r -i pe.qapaq.compartida.a "$apks/app-sintetica-debug.apk"
esperar_activo accesibilidad
# Android puede retirar la accesibilidad mientras reemplaza la app. El recolector tiene que decir lo mismo que el ajuste.
if [[ $(adb shell settings get secure enabled_accessibility_services) == "$app/"* ]]; then quedo=presente; else quedo=ausente; fi
espera 'reinstalada: accesibilidad como en el ajuste' "$(senal $app accesibilidad.concedido)" $quedo
if [[ $quedo == ausente ]]; then
    echo 'nota   Android retiró la accesibilidad al reinstalar. Se vuelve a autorizar'
    autorizar $app .Accesibilidad
    esperar_activo accesibilidad
fi
espera 'con instalador' "$(dato $app instalador)" presente:pe.qapaq.compartida.a
evaluar() { # revisa solo la app sintética, con la línea base de las revisiones anteriores
    jq -c --arg p "$app" 'select(.tipo == "observacion_app" and .paquete == $p)' "$medicion" > "$resultados/observacion.json"
    "$apks/qhawak-lab" evaluar "$apks/reglas.json" "$apks/indicadores.json" "$1" --linea-base "$resultados/base.json" \
        "$resultados/observacion.json" > "$resultados/informe-$1.json"
    jq -r '.apps[0] | [.gravedad, .origen_anterior.origen // "sin", .origen_anterior.fecha // "fecha"] | join(" ")' "$resultados/informe-$1.json"
}
espera 'con instalador: gravedad' "$(evaluar 2026-12-26)" 'critica sin fecha'
# Consta que la instaló otra app. Eso basta para el origen, aunque Android no diga quién lo pidió: ESP-02 es un hallazgo.
espera 's04_r04 CAD-03' "$(jq '[.historias.grupos[]?.cadenas[]?.id] | index("CAD-03") != null' "$resultados/informe-2026-12-26.json")" true
espera 's02_r01 leer' "$(capacidad leer_pantalla activa 2026-12-26)" presente:total
espera 's02_r01 tocar' "$(capacidad tocar_por_la_persona activa 2026-12-26)" presente:total
adb uninstall pe.qapaq.compartida.a
exportar
espera 'sin instalador' "$(dato $app instalador)" ausente
# Desde Android 14 consta que la inició ADB, así que el origen no se llega a perder.
if ((api >= 34)); then recuerdo='sin fecha'; else recuerdo='otro 2026-12-26'; fi
for dia in 2026-12-27 2026-12-28; do espera "sin instalador: gravedad, $dia" "$(evaluar $dia)" "critica $recuerdo"; done
rm "$resultados/base.json"
espera 'sin instalador ni memoria' "$(evaluar 2026-12-29)" "$(if ((api >= 34)); then echo critica; else echo alta; fi) sin fecha"

echo '== Servicio de accesibilidad que cambia en marcha'
adb shell settings put secure enabled_accessibility_services $app/.AccesibilidadCambiante
for _ in $(seq 10); do
    sleep 2
    exportar
    [[ $(configuracion enlazada) == *todas* ]] && break
done
espera 's02_r09 declarada' "$(configuracion manifiesto)" "$declarada"
espera 's02_r09 en marcha' "$(configuracion enlazada)" 'leer_ventana+gestos notificacion todas/null/null'
evaluar 2026-12-30 > /dev/null
espera 's02_r09 anota el cambio' "$(jq -r '[.apps[0].perfil.accesibilidad.servicios[].cambio_en_marcha.estado] | index("presente") != null' "$resultados/informe-2026-12-30.json")" true
espera 's02_r09 leer todas' "$(capacidad leer_pantalla activa 2026-12-30)" presente:total

echo '== Servicio de accesibilidad que no declara su tipo de respuesta'
adb shell settings put secure enabled_accessibility_services $app/.AccesibilidadSinTipo
sleep 5
exportar
acceso accesibilidad presente presente presente
espera 's02_r08 sin tipo: declarada' "$(configuracion manifiesto)" ' todas/null/null' '  todas/null/null'
espera 's02_r08 sin tipo: en marcha' "$(configuracion enlazada)" $restringido '  todas/null/null'

echo '== Accesos retirados'
adb shell settings delete secure enabled_accessibility_services
if ((api >= 28)); then
    adb shell cmd notification disallow_listener $app/$app.Notificaciones
else
    adb shell settings delete secure enabled_notification_listeners
fi
adb shell appops set $app SYSTEM_ALERT_WINDOW deny
adb shell settings put global development_settings_enabled 0
sleep 3
exportar
acceso accesibilidad presente ausente ausente
acceso notificaciones presente ausente ausente
[[ $moderno == no ]] || acceso superposicion presente ausente ausente
if ((api >= 37)); then apagado=$restringido; else apagado=ausente; fi
espera opciones_desarrollador "$(senal dispositivo dispositivo.opciones_desarrollador)" $apagado

echo '== Apps que intentan ocultarse'
apps=$(medida apps)
hostil() { # nombre, paquete y desde qué API la rechaza Android. Falso si la rechaza.
    echo "-- $1"
    if ! adb install -t -r "$apks/$1.apk" > "$resultados/$1.txt" 2>&1; then
        tail -n 2 "$resultados/$1.txt" | cut -c1-300
        espera "$1: rechazada solo desde API $3" "$((api >= $3))" 1
        return 1
    fi
    autorizar "$2" .Nada
    exportar
    espera "$1: sigue autorizada" "$(adb shell settings get secure enabled_accessibility_services | cut -d/ -f1)" "$2"
    espera "$1: la recolección termina y ve todas" "$(medida apps)" $((apps + 1))
    espera "$1: la app sintética sigue" "$(dato $app version_codigo)" presente:7
    espera "$1: accesibilidad autorizada" "$(senal "$2" accesibilidad.concedido)" presente
}
if hostil hostil-nombre pe.qapaq..raro 99; then
    espera 'nombre: certificado' "$(dato pe.qapaq..raro certificados_sha256 | cut -d: -f1)" presente
    "$apks/qhawak-lab" medir "$apks/reglas.json" "$apks/indicadores.json" 2026-12-26 "$medicion" > "$resultados/raro.txt"
    adb uninstall pe.qapaq..raro
fi
if hostil hostil-permisos pe.qapaq.permisos 99; then
    espera 'permisos: certificado' "$(dato pe.qapaq.permisos certificados_sha256 | cut -d: -f1)" presente
    espera 'permisos: lo ilegible no es ausente' "$(senal pe.qapaq.permisos sms.declarado)" no_comprobable:error_lectura presente
    adb uninstall pe.qapaq.permisos
fi
if hostil hostil-ficha pe.qapaq.ficha 35; then
    espera 'ficha: la lista cortada se detecta' "$(medida inventario_completo)" false
    adb uninstall pe.qapaq.ficha
fi
echo '-- dos apps con el mismo usuario'
adb install -t -r "$apks/compartida-a.apk"
adb install -t -r "$apks/compartida-b.apk"
adb shell pm grant pe.qapaq.compartida.a android.permission.READ_SMS
autorizar pe.qapaq.compartida.b .Nada
exportar
for quien in a b; do
    espera "compartida.$quien: sms declarado" "$(senal pe.qapaq.compartida.$quien sms.declarado)" presente
    espera "compartida.$quien: sms concedido" "$(senal pe.qapaq.compartida.$quien sms.concedido)" presente
done
espera 'compartida.b: superposición' "$(senal pe.qapaq.compartida.b superposicion.declarado)" ausente
espera 'compartida.b: accesibilidad' "$(senal pe.qapaq.compartida.b accesibilidad.activo)" presente
# Es también la evasión de TRO-01: no declara la superposición.
"$apks/qhawak-lab" medir "$apks/reglas.json" "$apks/indicadores.json" 2026-12-26 "$medicion" > "$resultados/reglas.txt"
# Tampoco tiene icono: si el origen consta, ESP-02 sustituye a TRO-02.
if [[ $estado == hallazgo ]]; then cual=ESP-02; else cual=TRO-02; fi
espera "compartida.b: $cual" "$(regla $cual $estado pe.qapaq.compartida.b)" 1
espera 'compartida.b: TRO-02 no se repite' "$(regla TRO-02 hallazgo pe.qapaq.compartida.b)" 0
espera 'compartida.b: ACC-02' "$(regla ACC-02 hallazgo pe.qapaq.compartida.b)" $por_revisar
espera 'compartida.b: TRO-01' "$(regla TRO-01 hallazgo pe.qapaq.compartida.b)" 0
adb shell pm disable-user --user 0 pe.qapaq.compartida.a
exportar
espera 's07_r07 desactivada en Ajustes' "$(dato_crudo pe.qapaq.compartida.a habilitada)" false
espera 's07_r07 la otra no' "$(dato_crudo pe.qapaq.compartida.b habilitada)" true
adb uninstall pe.qapaq.compartida.b
adb uninstall pe.qapaq.compartida.a
echo '-- hostil-biblioteca'
if adb install -t -r "$apks/hostil-biblioteca.apk"; then
    # Android puede añadirle la versión al nombre.
    nombre=$(adb shell dumpsys package | tr -d '\r' | grep -oE 'pe\.qapaq\.biblioteca(_1)?' | sort -u | tail -n 1)
    echo "nota   Android la llama $nombre"
    autorizar "$nombre" pe.qapaq.biblioteca.Nada
    exportar
    # Android 15 puede quitarla del ajuste. Entonces no está autorizada, y eso es lo que debe decir el recolector.
    if [[ $(adb shell settings get secure enabled_accessibility_services) == "$nombre"* ]]; then quedo=presente; else quedo=ausente; fi
    espera 'biblioteca: accesibilidad autorizada' "$(senal "$nombre" accesibilidad.concedido)" $quedo
    cp "$medicion" "$resultados/medicion-biblioteca.jsonl"
    adb shell dumpsys package "$nombre" > "$resultados/biblioteca.txt"
    # Si Android no la describe, su versión no se puede leer: solo así se prueba lo que interesa.
    if ((api >= 33)); then ficha=no_comprobable:error_lectura; else ficha=presente:1; fi
    espera 'biblioteca: ficha' "$(dato "$nombre" version_codigo)" $ficha
    espera 'biblioteca: no desaparece' "$(jq -r 'select(.paquete // "" | startswith("pe.qapaq.biblioteca")) | .paquete' "$medicion")" "$nombre"
    adb shell settings delete secure enabled_accessibility_services
    sleep 3
    exportar
    espera 'biblioteca: no impide el inventario completo' "$(medida inventario_completo)" true
    espera 'biblioteca: tampoco sin accesos' "$(medida apps)" $((apps + 1))
    adb uninstall "$nombre" || adb uninstall pe.qapaq.biblioteca
else
    espera 'biblioteca: se instala' no si
fi
adb shell settings delete secure enabled_accessibility_services
exportar
espera 'al quitarlas, inventario completo' "$(medida inventario_completo)" true

echo '== Instalador falseado con ADB'
adb install -t -r -i com.android.settings "$apks/app-sintetica-debug.apk"
exportar
espera instalador "$(dato $app instalador)" presente:com.android.settings
espera 's04_r07 reinstalar no cambia la primera fecha' "$(dato_crudo $app instalada)" "$instalada_antes"
espera 's09_r06 pero sí la de actualización' "$(($(dato_crudo $app actualizada) > instalada_antes))" 1
[[ $moderno == no ]] || espera iniciador "$(dato $app iniciador)" "$iniciador"

echo '== Pantallas de cada paso'
# La pantalla de una sola app existe desde Android 11, y pide que ya lea las notificaciones.
if ((api >= 28)); then adb shell cmd notification allow_listener $app/$app.Notificaciones; sleep 2; fi
adb shell am instrument -w -e prueba ajustes -e paquetes $app "$lab/.ExportarMedicion" | tr -d '\r' > "$resultados/pantallas.txt"
cat "$resultados/pantallas.txt"
pantalla() { awk -v a="$1" '$1 == a { print $2 }' "$resultados/pantallas.txt"; }
for accion in lista_de_accesibilidad administradores lista_de_notificaciones superposicion_de_la_app lista_de_superposicion \
    instalar_desde_la_app ficha_de_la_app dialogo_de_desinstalar modo_avion conexiones desarrollador vpn seguridad ajustes; do
    espera "s10_r09 hay pantalla: $accion" "$([[ $(pantalla $accion) == */* ]] && echo si)" si
done
if [[ $moderno == si ]]; then
    espera 's10_r09 notificaciones de la app' "$([[ $(pantalla notificaciones_de_la_app) == */* ]] && echo si)" si
else
    espera 's10_r09 notificaciones de la app' "$(pantalla notificaciones_de_la_app)" ninguna
fi
espera 's10_r11 la falsa se ofrece' "$(adb shell cmd package query-activities --brief -a android.settings.ACCESSIBILITY_SETTINGS | grep -c "$app/")" 1
espera 's10_r11 y no se elige' "$(grep -c "$app/" "$resultados/pantallas.txt" || true)" 0
echo '== Después de desinstalar'
retirada() { # paquete: lo que queda de ella
    adb shell am instrument -w -e prueba retirada -e paquetes "$1" "$lab/.ExportarMedicion" | grep -o '{.*}'
}
otra=pe.qapaq.compartida.b
adb install -t -r "$apks/compartida-b.apk"
autorizar $otra .Nada
espera 's11_r03 con accesos' "$(retirada $otra | jq -r .con_accesos)" presente
adb uninstall $otra
sleep 3
espera 's11_r03 al desinstalar no queda nada' "$(retirada $otra)" \
    '{"archivada":"ausente","con_accesos":"ausente","con_dueno":"ausente","otro_perfil":"ausente"}'
if ((api >= 35)); then
    # Android solo archiva si quien la instaló sabe restaurarla. Si aquí no se puede, no queda comprobado.
    adb install -t -r -i com.android.vending "$apks/compartida-b.apk"
    adb shell pm archive $otra 2>&1 | tee "$resultados/archivar.txt" || true
    if adb shell pm path $otra | grep -q '^package:'; then
        echo 'nota   s11_r05 este emulador no archiva: sin comprobar'
    else
        espera 's11_r05 archivada' "$(retirada $otra | jq -r .archivada)" presente
    fi
    adb uninstall $otra || true
fi

echo '== Dueña del dispositivo'
if adb shell dpm set-device-owner $app/.Administrador; then
    exportar
    # Así se nombraría dueña a una app espía: no debe librarla de las reglas.
    espera mdm "$(senal $app app.gestionada_por_mdm)" $restringido
    espera ajustes.mdm "$(senal com.android.settings app.gestionada_por_mdm)" $restringido
    espera 's11_r04 con administración' "$(retirada $otra | jq -r .con_dueno)" presente
else
    echo 'FALLO  no se pudo nombrar dueña del dispositivo'
    fallos=$((fallos + 1))
fi

echo '== Línea base'
adb install -t -r "$apks/android-debug-androidTest.apk"
adb shell am instrument -w pe.qapaq.qhawak.deteccion.recolector.android.test/androidx.test.runner.AndroidJUnitRunner \
    | tee "$resultados/linea-base.txt"
espera 'pruebas de la línea base' "$(grep -c '^OK (1 test)' "$resultados/linea-base.txt")" 1

echo '== Etiquetas enormes'
# Las pruebas anteriores pueden haber dejado apps instaladas: se cuentan otra vez, con la lista de Android.
apps=$(adb shell pm list packages | wc -l)
if hostil hostil-etiqueta-larga pe.qapaq.larga 35; then
    espera 'larga: etiqueta recortada' "$(dato pe.qapaq.larga etiqueta | wc -m)" 210
    adb uninstall pe.qapaq.larga
fi
instalada=no
if ((api >= 35)); then
    echo 'nota   Android rechaza ya la anterior, que es más corta'
elif adb install -t -r "$apks/hostil-etiqueta.apk"; then
    instalada=si
else
    echo 'nota   el propio Android se cerró al instalarla; se espera a que vuelva'
    adb wait-for-device
    for _ in $(seq 60); do
        if adb shell pm path $app > /dev/null 2>&1 && [[ $(adb shell getprop sys.boot_completed) == 1 ]]; then break; fi
        sleep 5
    done
    sleep 20
    if adb shell pm path pe.qapaq.etiqueta > /dev/null 2>&1; then instalada=si; fi
fi
if [[ $instalada == si ]]; then
    rm -f "$medicion"
    exportar || true
    cat "$resultados/salida.txt"
    if [[ -s $medicion ]]; then
        # Según la memoria del dispositivo cabe o no. Nunca llega entera.
        leida=$(dato pe.qapaq.etiqueta etiqueta)
        if [[ $leida != no_comprobable:error_lectura ]]; then leida=$(wc -m <<< "$leida"); fi
        espera 'etiqueta: recortada o sin leer' "$leida" no_comprobable:error_lectura 210
        espera 'etiqueta: las demás se leen' "$(dato $app etiqueta)" 'presente:Sintética «ñ»'
    else
        # Si cerró el proceso, no queda nada a medias, y la repetición sin etiquetas tiene que terminar.
        echo 'nota   la etiqueta cerró el proceso'
    fi
fi
exportar -e etiquetas no
espera 'sin etiquetas: termina y ve todas' "$(medida apps)" "$(adb shell pm list packages | wc -l)"
espera 'sin etiquetas: ninguna se lee' "$(dato $app etiqueta)" no_comprobable:error_lectura
espera 'sin etiquetas: tampoco los servicios' "$(jq -r --arg p "$app" 'select(.paquete == $p) | .accesibilidad_servicios.valor.servicios | map(.manifiesto.estado) | unique | join(",")' "$medicion")" no_comprobable
espera 'sin etiquetas: el resto de la app sí' "$(dato $app version_codigo)" presente:7
if [[ $instalada == si ]]; then
    espera 'sin etiquetas: la enorme también se lee' "$(dato pe.qapaq.etiqueta version_codigo)" presente:1
    adb uninstall pe.qapaq.etiqueta
fi
cp "$medicion" "$resultados/medicion-sin-etiquetas.jsonl"

echo '== Iconos'
adb shell am instrument -w -e prueba iconos "$lab/.ExportarMedicion" | grep -o '{.*}' | tee "$resultados/iconos.txt"
adb exec-out run-as "$lab" cat files/iconos.jsonl > "$resultados/iconos.jsonl"
espera 's05_r08 nombre de la actividad' "$(jq -r --arg p "$lab" 'select(.paquete == $p).nombre_en_lanzador.valor' "$resultados/iconos.jsonl")" 'Así se ve'
espera 's05_r07 hay iconos' "$(($(jq .iconos "$resultados/iconos.txt") >= 5))" 1
"$apks/qhawak-lab" medir-parecido "$resultados/iconos.jsonl" | tee "$resultados/parecido.txt"

echo '== Certificado raíz añadido'
estado_del_telefono() { exportar; senal dispositivo "dispositivo.$1"; }
espera 's08_r03 sin ninguno' "$(estado_del_telefono certificados_anadidos)" ausente
espera 's08_r06 con administración' "$(estado_del_telefono con_administracion)" presente
if adb root 2>&1 | grep -qE 'restarting|already'; then
    sleep 3
    adb wait-for-device
    openssl req -x509 -newkey rsa:2048 -nodes -keyout /dev/null -out prueba-raiz.pem -days 2 -subj '/CN=Prueba de laboratorio' 2> /dev/null
    archivo=$(openssl x509 -in prueba-raiz.pem -noout -subject_hash_old).0
    carpeta=/data/misc/user/0/cacerts-added
    adb push prueba-raiz.pem "/data/local/tmp/$archivo" > /dev/null
    adb shell "mkdir -p $carpeta && cp /data/local/tmp/$archivo $carpeta/ && chown -R system:system $carpeta && chmod 755 $carpeta && chmod 644 $carpeta/$archivo && restorecon -R $carpeta"
    espera 's08_r03 con uno' "$(estado_del_telefono certificados_anadidos)" presente
    adb shell "rm $carpeta/$archivo /data/local/tmp/$archivo"
    rm prueba-raiz.pem
    espera 's08_r03 al quitarlo' "$(estado_del_telefono certificados_anadidos)" ausente
    adb unroot > /dev/null 2>&1 || true
    sleep 3
    adb wait-for-device
else
    echo 'nota   s08_r03 este emulador no deja añadirlo: sin comprobar'
fi

echo '== Abrir las pantallas'
# Va lo último: en Android 17, el sistema del emulador a veces se cae después de cambiar de pantalla.
adb shell dpm remove-active-admin $app/.Administrador || true
sistema() { adb shell pidof system_server 2> /dev/null | tr -d '\r' || true; }
abrir_y_mirar() { # acción: qué respondió y si se ve
    local paquete respuesta encima=''
    paquete=$(pantalla "$1" | cut -d/ -f1)
    respuesta=$(adb shell am instrument -w -e prueba abrir -e accion "$1" -e paquetes $app "$lab/.ExportarMedicion" 2>&1 | grep -oE 'ABIERTA|SIN_PANTALLA|NO_ES_DEL_SISTEMA' || true)
    for _ in 1 2 3 4 5 6 7 8; do
        sleep 1
        encima=$(adb shell dumpsys activity activities 2> /dev/null | tr -d '\r' | grep -E 'opResumedActivity|mResumedActivity' | head -n 1 || true)
        [[ $encima == *" $paquete/"* ]] && break
    done
    if [[ $encima == *" $paquete/"* ]]; then echo "$respuesta a la vista"; else echo "$respuesta «$encima»"; fi
}
for accion in lista_de_accesibilidad administradores ficha_de_la_app dialogo_de_desinstalar; do
    # El emulador de Android 17 a veces reinicia su sistema al cambiar de pantalla. Solo entonces se repite.
    for _ in 1 2 3; do
        antes=$(sistema)
        visto=$(abrir_y_mirar $accion)
        adb shell input keyevent KEYCODE_HOME || true
        sleep 2
        [[ -n $antes && $(sistema) == "$antes" ]] && break
        echo "nota   el sistema del emulador se reinició al abrir $accion. Se repite"
        for _ in $(seq 60); do
            adb shell pm path android 2> /dev/null | grep -q '^package:' && break
            sleep 2
        done
        sleep 20
    done
    espera "s10_r09 abrir: $accion" "$visto" 'ABIERTA a la vista'
done
instalada=''
for _ in $(seq 30); do
    instalada=$(adb shell pm path $app 2> /dev/null | grep -c '^package:' || true)
    [[ $instalada == 1 ]] && break
    sleep 2
done
espera 's10_r01 abrir el diálogo no la desinstala' "$instalada" 1

echo "$fallos fallos en API $api"
((fallos == 0))
