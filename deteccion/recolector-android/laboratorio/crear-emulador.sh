#!/usr/bin/env bash
# Crea y arranca un emulador en el CI. Uso: crear-emulador.sh <imagen de sistema>
# No acepta licencias: si la imagen pide una que el equipo no tenga aceptada, no se instala y esto falla.
set -euo pipefail

imagen=$1
# El creador y el emulador no siempre buscan los dispositivos en la misma carpeta.
export ANDROID_AVD_HOME=$HOME/.android/avd
mkdir -p "$ANDROID_AVD_HOME"
herramientas=$ANDROID_HOME/cmdline-tools/latest/bin
"$herramientas/sdkmanager" "$imagen" emulator platform-tools < /dev/null > sdkmanager.txt || true
if [[ ! -d $ANDROID_HOME/${imagen//;//} || ! -x $ANDROID_HOME/emulator/emulator ]]; then
    grep -v '%' sdkmanager.txt | tail -n 60
    exit 1
fi
echo no | "$herramientas/avdmanager" create avd --name prueba --package "$imagen" --device pixel
echo 'KERNEL=="kvm", GROUP="kvm", MODE="0666", OPTIONS+="static_node=kvm"' | sudo tee /etc/udev/rules.d/99-kvm.rules
sudo udevadm control --reload-rules
sudo udevadm trigger --name-match=kvm
export PATH=$PATH:$ANDROID_HOME/platform-tools
"$ANDROID_HOME/emulator/emulator" -version > version.txt || true
grep -m 1 version version.txt || true

arrancar() { # dispositivo y opciones
    local avd=$1
    shift
    nohup "$ANDROID_HOME/emulator/emulator" -avd "$avd" -no-window -no-audio -no-boot-anim -no-snapshot -no-metrics \
        -gpu swiftshader_indirect -memory 4096 -partition-size 6144 "$@" > emulador.txt 2>&1 &
    timeout 180 adb wait-for-device && esperar
}
esperar() {
    for _ in $(seq 80); do
        [[ $(adb shell getprop sys.boot_completed 2> /dev/null | tr -d '\r') == 1 ]] && adb shell pm path android > /dev/null 2>&1 && return
        sleep 3
    done
    return 1
}
estable() {
    adb logcat -b crash -c || true
    sleep 60
    ! adb logcat -b crash -d | grep -m 1 'Cmdline: /system/bin/surfaceflinger' && esperar
}
apagar() {
    adb emu kill || true
    sleep 8
    pkill -9 qemu-system || true
    sleep 3
}
if [[ $imagen != *android-37* ]]; then
    if arrancar prueba && sleep 15; then exit 0; fi
    tail -n 60 emulador.txt
    exit 1
fi

# EXPERIMENTO TEMPORAL: qué hace estable a Android 17.
"$herramientas/sdkmanager" --list < /dev/null 2> /dev/null | grep -E 'system-images;android-(37|3[89]|C).*x86_64' || true
"$herramientas/sdkmanager" --list --channel=3 < /dev/null 2> /dev/null | grep -E '^ *emulator ' || true
probar() { echo "=== $1"; if estable; then echo "ESTABLE: $1"; exit 0; fi; echo "INESTABLE: $1"; }
arrancar prueba -feature -GLDMA,-GLDMA2,-GLDirectMem || true
probar 'sin DMA'
apagar
arrancar prueba || true
adb root || true
adb wait-for-device
for _ in $(seq 30); do adb shell cmd overlay enable-exclusive --category com.android.internal.systemui.navbar.threebutton 2>&1 && break; sleep 2; done
probar 'tres botones'
for _ in $(seq 60); do adb shell pm disable --user 0 com.android.systemui 2>&1 | grep -i disabled && break; sleep 2; done
adb shell 'stop; sleep 3; start' || true
sleep 20
esperar || true
probar 'sin SystemUI'
apagar
for otra in 'system-images;android-37.0;default;x86_64' 'system-images;android-37.0;google_atd;x86_64' \
    'system-images;android-37.0;aosp_atd;x86_64' 'system-images;android-37.0;google_apis_ps16k;x86_64' \
    'system-images;android-37.1;google_apis;x86_64' 'system-images;android-37.0;google_apis_playstore;x86_64'; do
    "$herramientas/sdkmanager" "$otra" < /dev/null > /dev/null 2>&1 || true
    [[ -d $ANDROID_HOME/${otra//;//} ]] || { echo "No disponible: $otra"; continue; }
    rm -rf "$ANDROID_HOME/${imagen//;//}"
    echo no | "$herramientas/avdmanager" create avd --force --name otra --package "$otra" --device pixel > /dev/null
    arrancar otra || true
    probar "$otra"
    apagar
done
exit 1
