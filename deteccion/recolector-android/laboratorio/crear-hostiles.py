"""Crea APK sin código que intentan ocultarse del recolector. No hacen nada.

Uso: crear-hostiles.py <carpeta de salida>. Necesita ANDROID_HOME y JAVA_HOME. Firma con una clave que crea y borra.
"""

import os
import subprocess
import sys
import zipfile
from pathlib import Path

SDK = Path(os.environ["ANDROID_HOME"])
HERRAMIENTAS = max((SDK / "build-tools").glob("3[4-9]*"), key=lambda p: [int(n) for n in p.name.split("-")[0].split(".")])
KEYTOOL = Path(os.environ["JAVA_HOME"]) / "bin" / "keytool"

MANIFIESTO = """<manifest xmlns:android="http://schemas.android.com/apk/res/android" package="{paquete}"
    android:versionCode="1">
    <uses-sdk android:minSdkVersion="26" android:targetSdkVersion="33" />
    {permisos}
    <application android:hasCode="false" android:label="{etiqueta}" android:testOnly="true">
        <service android:name=".Nada" android:exported="false"
            android:permission="android.permission.BIND_ACCESSIBILITY_SERVICE">
            <intent-filter>
                <action android:name="android.accessibilityservice.AccessibilityService" />
            </intent-filter>
        </service>
        {extra}
    </application>
</manifest>
"""


def crear(salida, clave, nombre, paquete, permisos=(), etiqueta="Hostil", extra="", paquete_final=None):
    manifiesto = salida / f"{nombre}.xml"
    crudo, alineado = salida / f"{nombre}.crudo", salida / f"{nombre}.alineado"
    pedidos = "\n".join(f'<uses-permission android:name="{p}" />' for p in permisos)
    texto = MANIFIESTO.format(paquete=paquete, permisos=pedidos, etiqueta=etiqueta, extra=extra)
    manifiesto.write_text(texto, encoding="utf-8")
    plataforma = SDK / "platforms" / "android-35" / "android.jar"
    ejecutar(HERRAMIENTAS / "aapt2", "link", "--manifest", manifiesto, "-I", plataforma, "-o", crudo)
    if paquete_final:
        renombrar(crudo, paquete, paquete_final)
    ejecutar(HERRAMIENTAS / "zipalign", "-f", "4", crudo, alineado)
    ejecutar(
        HERRAMIENTAS / "apksigner", "sign", "--ks", clave, "--ks-pass", "pass:android",
        "--out", salida / f"{nombre}.apk", alineado,
    )
    for sobrante in (manifiesto, crudo, alineado, salida / f"{nombre}.apk.idsig"):
        sobrante.unlink(missing_ok=True)


def renombrar(apk, antes, despues):
    """Las herramientas de Android no dejan escribir estos nombres, pero un teléfono los acepta."""
    assert len(antes) == len(despues)
    with zipfile.ZipFile(apk) as origen:
        partes = {n: origen.read(n) for n in origen.namelist()}
    cambios = 0
    for codificacion in ("utf-8", "utf-16-le"):
        cambios += partes["AndroidManifest.xml"].count(antes.encode(codificacion))
        partes["AndroidManifest.xml"] = partes["AndroidManifest.xml"].replace(
            antes.encode(codificacion), despues.encode(codificacion)
        )
    assert cambios
    with zipfile.ZipFile(apk, "w") as destino:
        for nombre, datos in partes.items():
            destino.writestr(nombre, datos)


def ejecutar(*orden):
    subprocess.run([str(p) for p in orden], check=True)


salida = Path(sys.argv[1])
clave = salida / "desechable.p12"
ejecutar(
    KEYTOOL, "-genkeypair", "-keystore", clave, "-storetype", "PKCS12", "-storepass", "android", "-alias", "hostil",
    "-keyalg", "RSA", "-keysize", "2048", "-validity", "30", "-dname", "CN=Prueba hostil sin codigo",
)
crear(salida, clave, "hostil-nombre", "pe.qapaq.xraro", paquete_final="pe.qapaq..raro")
# Más de lo que cabe en una respuesta de Android, con el permiso que importa al final. Android 13 rechaza nombres de más
# de 512 caracteres.
permisos = [f"p{i}." + "x" * 490 for i in range(3000)] + ["android.permission.READ_SMS"]
crear(salida, clave, "hostil-permisos", "pe.qapaq.permisos", permisos=permisos)
crear(salida, clave, "hostil-ficha", "pe.qapaq.ficha", etiqueta="x" * 1_200_000)
# Android 13 y posteriores no describen las bibliotecas a las demás apps.
biblioteca = '<sdk-library android:name="pe.qapaq.sdk" android:versionMajor="1" />'
crear(salida, clave, "hostil-biblioteca", "pe.qapaq.biblioteca", extra=biblioteca)
clave.unlink()
