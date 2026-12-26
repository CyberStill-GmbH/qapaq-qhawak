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

esperar() { # a que Android termine de arrancar
    for _ in $(seq 120); do
        if [[ $(adb shell getprop sys.boot_completed 2> /dev/null | tr -d '\r') == 1 ]] && adb shell pm path android > /dev/null 2>&1; then
            return
        fi
        sleep 3
    done
    tail -n 40 emulador.txt
    return 1
}

nohup "$ANDROID_HOME/emulator/emulator" -avd prueba -no-window -no-audio -no-boot-anim -no-snapshot -no-metrics \
    -gpu swiftshader_indirect -memory 4096 -partition-size 6144 > emulador.txt 2>&1 &
if ! timeout 180 adb wait-for-device; then
    tail -n 60 emulador.txt
    exit 1
fi
esperar

if [[ $imagen == *android-37* ]]; then
    # En esta imagen, la barra de navegación hace caer en bucle el sistema gráfico, y con él Android entero. Se apaga la
    # interfaz del sistema, que el recolector no usa.
    # Mientras se cae, cualquier orden puede fallar: se repite hasta comprobar que quedó apagada.
    apagada() { [[ $(adb shell pm list packages -d com.android.systemui 2> /dev/null | tr -d '\r') == *com.android.systemui* ]]; }
    for _ in $(seq 60); do
        if [[ $(adb shell id -u 2> /dev/null | tr -d '\r') != 0 ]]; then
            adb root || true
        else
            adb shell pm disable --user 0 com.android.systemui || true
            if apagada; then break; fi
        fi
        sleep 2
        timeout 60 adb wait-for-device || true
    done
    sleep 15 # Para que Android guarde el cambio antes de reiniciarse.
    adb shell 'stop; sleep 3; setprop sys.boot_completed 0; start' || true
    sleep 20
    esperar
    apagada
    adb logcat -b crash -c || true
fi
sleep 45
caidas=$(adb logcat -b crash -d)
if [[ $caidas == *'Cmdline: /system/bin/surfaceflinger'* ]]; then
    echo 'El sistema gráfico del emulador se cae y nada de lo que siga valdría'
    exit 1
fi
