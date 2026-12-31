"""Crea APK sin código que intentan ocultarse del recolector. No hacen nada.

Uso: crear-hostiles.py <carpeta de salida>. Necesita ANDROID_HOME y JAVA_HOME. Firma con una clave que crea y borra.
"""

import os
import struct
import subprocess
import sys
import zipfile
from pathlib import Path

SDK = Path(os.environ["ANDROID_HOME"])
HERRAMIENTAS = max((SDK / "build-tools").glob("3[4-9]*"), key=lambda p: [int(n) for n in p.name.split("-")[0].split(".")])
KEYTOOL = Path(os.environ["JAVA_HOME"]) / "bin" / "keytool"

MANIFIESTO = """<manifest xmlns:android="http://schemas.android.com/apk/res/android" package="{paquete}"
    android:versionCode="1" {atributos}>
    <uses-sdk android:minSdkVersion="26" android:targetSdkVersion="{objetivo}" />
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


def crear(
    salida, clave, nombre, paquete, permisos=(), etiqueta="Hostil", extra="", paquete_final=None, atributos="", objetivo=33,
    letras=0,
):
    """Con `letras`, la etiqueta es un recurso de ese largo, que se carga entero al pedirla."""
    manifiesto = salida / f"{nombre}.xml"
    crudo, alineado = salida / f"{nombre}.crudo", salida / f"{nombre}.alineado"
    pedidos = "\n".join(f'<uses-permission android:name="{p}" />' for p in permisos)
    texto = MANIFIESTO.format(paquete=paquete, permisos=pedidos, etiqueta="@string/nombre" if letras else etiqueta,
        extra=extra, atributos=atributos, objetivo=objetivo)
    manifiesto.write_text(texto, encoding="utf-8")
    plataforma = SDK / "platforms" / "android-35" / "android.jar"
    ejecutar(HERRAMIENTAS / "aapt2", "link", "--manifest", manifiesto, "-I", plataforma, "-o", crudo, *recursos(salida, letras))
    if letras:
        inflar(crudo, letras)
    if paquete_final:
        renombrar(crudo, paquete, paquete_final)
    ejecutar(HERRAMIENTAS / "zipalign", "-f", "4", crudo, alineado)
    ejecutar(
        HERRAMIENTAS / "apksigner", "sign", "--ks", clave, "--ks-pass", "pass:android",
        "--out", salida / f"{nombre}.apk", alineado,
    )
    for sobrante in (manifiesto, crudo, alineado, salida / f"{nombre}.apk.idsig"):
        sobrante.unlink(missing_ok=True)


def recursos(salida, letras):
    if not letras:
        return []
    (salida / "res" / "values").mkdir(parents=True, exist_ok=True)
    textos = salida / "res" / "values" / "textos.xml"
    textos.write_text('<resources><string name="nombre">Hostil</string></resources>', encoding="utf-8")
    ejecutar(HERRAMIENTAS / "aapt2", "compile", textos, "-o", salida)
    compilado = salida / "values_textos.arsc.flat"
    for carpeta in (textos.unlink, textos.parent.rmdir, textos.parent.parent.rmdir):
        carpeta()
    return [compilado]


def inflar(apk, letras):
    """Cambia los textos de la tabla de recursos por uno enorme. Las herramientas de Android no dejan escribirlo."""
    with zipfile.ZipFile(apk) as origen:
        partes = {n: origen.read(n) for n in origen.namelist()}
    tabla = partes["resources.arsc"]
    assert struct.unpack_from("<HH", tabla) == (2, 12)
    tipo, _, tamano, cuantos = struct.unpack_from("<HHII", tabla, 12)
    assert tipo == 1
    # Largo en dos mitades, texto en UTF-16 y terminador. Todos los índices apuntan al mismo.
    datos = struct.pack("<HH", 0x8000 | letras >> 16, letras & 0xFFFF) + "ж".encode("utf-16-le") * letras + b"\0\0"
    datos += b"\0" * (-len(datos) % 4)
    inicio = 28 + 4 * cuantos
    textos = struct.pack("<HHIIIIII", 1, 28, inicio + len(datos), cuantos, 0, 0, inicio, 0) + b"\0" * 4 * cuantos + datos
    resto = tabla[12 + tamano:]
    partes["resources.arsc"] = struct.pack("<HHII", 2, 12, 12 + len(textos) + len(resto), 1) + textos + resto
    with zipfile.ZipFile(apk, "w", zipfile.ZIP_DEFLATED) as destino:
        for nombre, contenido in partes.items():
            destino.writestr(nombre, contenido)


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
# Dos apps con el mismo usuario: la segunda no pide los SMS, pero los tiene por la primera.
compartido = 'android:sharedUserId="pe.qapaq.compartido"'
crear(salida, clave, "compartida-a", "pe.qapaq.compartida.a", ["android.permission.READ_SMS"], atributos=compartido)
crear(salida, clave, "compartida-b", "pe.qapaq.compartida.b", atributos=compartido)
# La versión 29 permite comprimir los recursos: el archivo ocupa poco y al leerlo no cabe en la memoria de una app.
crear(salida, clave, "hostil-etiqueta-larga", "pe.qapaq.larga", objetivo=29, letras=1_000_000)
crear(salida, clave, "hostil-etiqueta", "pe.qapaq.etiqueta", objetivo=29, letras=120_000_000)
(salida / "values_textos.arsc.flat").unlink()
clave.unlink()
