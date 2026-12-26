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

arrancar() { # opciones del emulador
    "$ANDROID_HOME/emulator/emulator" -avd prueba -no-window -no-audio -no-boot-anim -no-snapshot -no-metrics \
        -memory 4096 -partition-size 6144 "$@" > emulador.txt 2>&1 &
    timeout 180 adb wait-for-device || return 1
    for _ in $(seq 120); do
        if [[ $(adb shell getprop sys.boot_completed 2> /dev/null | tr -d '\r') == 1 ]] && adb shell pm path android > /dev/null 2>&1; then
            sleep 45
            # Un sistema gráfico que se cae arrastra a Android entero.
            ! adb logcat -b crash -d | grep -m 1 'Cmdline: /system/bin/surfaceflinger'
            return
        fi
        sleep 3
    done
    return 1
}

# La primera sirve hasta Android 16. Con la imagen de Android 17, el sistema gráfico se cae en bucle.
for opciones in '-gpu swiftshader_indirect' \
    '-gpu swiftshader_indirect -feature -GLDirectMem,-HasSharedSlotsHostMemoryAllocator' \
    '-gpu swiftshader' '-gpu lavapipe' '-gpu swangle_indirect' '-gpu guest'; do
    echo "Arrancando con: $opciones"
    # shellcheck disable=SC2086
    if arrancar $opciones; then
        echo "Estable con: $opciones"
        disown -a
        exit 0
    fi
    tail -n 15 emulador.txt
    adb emu kill || true
    kill %% 2> /dev/null || true
    wait || true
done
exit 1
