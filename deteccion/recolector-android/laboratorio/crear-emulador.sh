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
nohup "$ANDROID_HOME/emulator/emulator" -avd prueba -no-window -no-audio -no-boot-anim -no-snapshot -no-metrics \
    -gpu swiftshader_indirect -memory 3072 -partition-size 6144 > emulador.txt 2>&1 &
export PATH=$PATH:$ANDROID_HOME/platform-tools
if ! timeout 180 adb wait-for-device; then
    tail -n 60 emulador.txt
    exit 1
fi
for _ in $(seq 120); do
    if [[ $(adb shell getprop sys.boot_completed 2> /dev/null | tr -d '\r') == 1 ]] && adb shell pm path android > /dev/null 2>&1; then
        sleep 15
        exit 0
    fi
    sleep 3
done
tail -n 40 emulador.txt
exit 1
