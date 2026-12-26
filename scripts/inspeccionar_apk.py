#!/usr/bin/env python3
"""Inspecciona APK: firma, datos de desarrollo, JNI legado y alineación de 16 KB."""
from __future__ import annotations

import os
import struct
import subprocess
import sys
import zipfile
from pathlib import Path

RAIZ = Path(__file__).resolve().parents[1]
ABIS_64 = {"arm64-v8a", "x86_64", "mips64"}
PROHIBIDO_RELEASE = (
    b"ObservacionFalsa",
    b"pe.qapaq.prueba",
    b"pe/qapaq/qhawak/core/pruebas",
    b"sesion_desarrollo",
    b"sesionDesarrollo",
    b"Desarrollo",
)


def herramienta(nombre: str) -> Path:
    sdk = Path(os.environ.get("ANDROID_HOME") or os.environ.get("ANDROID_SDK_ROOT") or "")
    ruta = sdk / "build-tools/35.0.0" / nombre
    if not ruta.exists():
        raise SystemExit(f"No está {ruta}")
    return ruta


def readelf() -> Path:
    sdk = Path(os.environ.get("ANDROID_HOME") or os.environ.get("ANDROID_SDK_ROOT") or "")
    ruta = sdk / "ndk/28.2.13676358/toolchains/llvm/prebuilt/linux-x86_64/bin/llvm-readelf"
    if not ruta.exists():
        raise SystemExit(f"No está {ruta}")
    return ruta


def correr(args: list[str]) -> subprocess.CompletedProcess[str]:
    return subprocess.run(args, check=False, text=True, capture_output=True)


def alineacion_zip(apk: Path) -> None:
    datos = apk.read_bytes()
    with zipfile.ZipFile(apk) as z:
        for info in z.infolist():
            if not info.filename.startswith("lib/") or not info.filename.endswith(".so"):
                continue
            abi = info.filename.split("/")[1]
            if info.compress_type != zipfile.ZIP_STORED:
                raise SystemExit(f"{apk.name}: {info.filename} está comprimida")
            nombre, extra = struct.unpack_from("<HH", datos, info.header_offset + 26)
            inicio = info.header_offset + 30 + nombre + extra
            if abi in ABIS_64 and inicio % 16384 != 0:
                raise SystemExit(
                    f"{apk.name}: {info.filename} empieza en {inicio}, no alineado a 16 KB dentro del APK"
                )


def alineacion_elf(so: Path, abi: str) -> None:
    if abi not in ABIS_64:
        return
    salida = correr([str(readelf()), "-l", str(so)])
    if salida.returncode != 0:
        raise SystemExit(salida.stderr or f"llvm-readelf falló en {so}")
    cargas = [linea for linea in salida.stdout.splitlines() if "LOAD" in linea]
    if not cargas:
        raise SystemExit(f"{so} no tiene segmentos LOAD")
    for linea in cargas:
        alineacion = int(linea.split()[-1], 16)
        if alineacion < 16384:
            raise SystemExit(f"{so}: LOAD alineado a {alineacion}, menor que 16384")


def simbolos_jni_legado(so: Path) -> None:
    nm = readelf().with_name("llvm-nm")
    salida = correr([str(nm), "-D", str(so)])
    texto = salida.stdout
    if "Java_pe_qapaq_qhawak" in texto or "JNI_OnLoad" in texto:
        raise SystemExit(f"{so} todavía exporta JNI legado")


def xml_apk(apk: Path) -> str:
    aapt = herramienta("aapt")
    textos = []
    with zipfile.ZipFile(apk) as z:
        nombres = [n for n in z.namelist() if n.startswith("res/") and n.endswith(".xml")]
    for nombre in nombres:
        salida = correr([str(aapt), "dump", "xmltree", str(apk), nombre])
        if salida.returncode == 0:
            textos.append(salida.stdout)
    return "\n".join(textos)


def exige_exclusion_en_apk(apk: Path) -> None:
    texto = xml_apk(apk)
    if "E: data-extraction-rules" not in texto or "E: full-backup-content" not in texto:
        raise SystemExit(f"{apk.name} no contiene las reglas de extracción")
    for seccion in ("cloud-backup", "device-transfer"):
        if f"E: {seccion}" not in texto:
            raise SystemExit(f"{apk.name} no declara {seccion}")
    for dominio in ("root", "file", "database", "sharedpref", "external"):
        if texto.count(f'domain="{dominio}"') < 3:
            raise SystemExit(f"{apk.name} no excluye {dominio} en copia, transferencia y respaldo")


def inspeccionar(apk: Path, release: bool) -> None:
    if not apk.is_file():
        raise SystemExit(f"No está {apk}")
    with zipfile.ZipFile(apk) as z:
        nombres = z.namelist()
        if release:
            if any(n.startswith("META-INF/") and n.endswith((".RSA", ".DSA", ".EC", ".SF")) for n in nombres):
                raise SystemExit(f"{apk.name} parece firmada")
            blob = b"".join(z.read(n) for n in nombres if n.endswith((".dex", ".arsc", ".xml")))
            for marca in PROHIBIDO_RELEASE:
                if marca in blob:
                    raise SystemExit(f"{apk.name} contiene {marca.decode()}")
        libs = [n for n in nombres if n.startswith("lib/") and n.endswith(".so")]
        if not any(n.endswith("/libqhawak.so") for n in libs):
            raise SystemExit(f"{apk.name} no contiene libqhawak.so")
        destino = Path("/tmp") / f"inspeccion-{apk.stem}"
        if destino.exists():
            for previo in destino.rglob("*"):
                if previo.is_file():
                    previo.unlink()
        destino.mkdir(parents=True, exist_ok=True)
        for nombre in libs:
            extraido = destino / nombre
            extraido.parent.mkdir(parents=True, exist_ok=True)
            extraido.write_bytes(z.read(nombre))
            abi = nombre.split("/")[1]
            alineacion_elf(extraido, abi)
            if nombre.endswith("/libqhawak.so"):
                simbolos_jni_legado(extraido)
    exige_exclusion_en_apk(apk)
    alineacion_zip(apk)
    zipalign = correr([str(herramienta("zipalign")), "-c", "-P", "16", "4", str(apk)])
    if zipalign.returncode != 0:
        raise SystemExit(zipalign.stdout + zipalign.stderr)
    print(f"APK ok: {apk}")


def main() -> int:
    if len(sys.argv) < 3:
        print("uso: inspeccionar_apk.py <debug|release> <apk>...")
        return 2
    release = sys.argv[1] == "release"
    for ruta in sys.argv[2:]:
        inspeccionar(Path(ruta), release)
    return 0


if __name__ == "__main__":
    sys.exit(main())
