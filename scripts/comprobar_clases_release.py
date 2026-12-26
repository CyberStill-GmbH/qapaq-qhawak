#!/usr/bin/env python3
"""Comprueba en el DEX de personalRelease que no queden clases de adaptadores falsos.

R8 puede ofuscar el nombre. El mapa de personalRelease traduce el nombre original
al nombre que queda en el DEX. La búsqueda usa ambos.
"""
from __future__ import annotations

import sys
import zipfile
from pathlib import Path

PAQUETE = "pe.qapaq.qhawak.core.pruebas"
CLASE = "pe.qapaq.qhawak.core.pruebas.ObservacionFalsa"


def descriptor(nombre: str) -> bytes:
    return ("L" + nombre.replace(".", "/") + ";").encode()


def mapa_clases(ruta: Path) -> dict[str, str]:
    if not ruta.is_file():
        raise SystemExit(f"No está el mapa de R8: {ruta}")
    clases: dict[str, str] = {}
    for linea in ruta.read_text(encoding="utf-8").splitlines():
        if not linea or linea.startswith("#") or linea.startswith(" ") or " -> " not in linea:
            continue
        if not linea.endswith(":"):
            continue
        original, resto = linea.split(" -> ", 1)
        clases[original] = resto[:-1]
    if not clases:
        raise SystemExit(f"El mapa de R8 no declara clases: {ruta}")
    return clases


def dex_apk(apk: Path) -> bytes:
    if not apk.is_file():
        raise SystemExit(f"No está {apk}")
    with zipfile.ZipFile(apk) as z:
        bloques = [z.read(nombre) for nombre in z.namelist() if nombre.endswith(".dex")]
    if not bloques:
        raise SystemExit(f"{apk.name} no contiene DEX")
    return b"".join(bloques)


def clases_falsas(mapa: dict[str, str]) -> dict[str, str]:
    return {
        original: ofuscado
        for original, ofuscado in mapa.items()
        if original == CLASE or original.startswith(PAQUETE + ".")
    }


def exige_ausencia(apk: Path, mapa_ruta: Path) -> None:
    mapa = mapa_clases(mapa_ruta)
    dex = dex_apk(apk)
    presentes = clases_falsas(mapa)
    if presentes:
        detalle = ", ".join(f"{original} -> {ofuscado}" for original, ofuscado in sorted(presentes.items()))
        raise SystemExit(f"{apk.name}: el mapa de R8 conserva adaptadores falsos: {detalle}")
    marcas = (
        descriptor(CLASE),
        descriptor(PAQUETE),
        b"pe/qapaq/qhawak/core/pruebas",
        b"ObservacionFalsa",
    )
    for marca in marcas:
        if marca in dex:
            raise SystemExit(f"{apk.name}: el DEX contiene {marca.decode()}")
    print(
        f"Clases ok: {apk.name} no contiene {CLASE} ni {PAQUETE}, "
        f"ni su nombre ofuscado según {mapa_ruta.name}"
    )


def exige_presencia_debug(apk: Path) -> None:
    dex = dex_apk(apk)
    if descriptor(CLASE) not in dex and b"ObservacionFalsa" not in dex:
        raise SystemExit(f"{apk.name} de depuración debe contener {CLASE} para validar la búsqueda")
    print(f"Control de búsqueda ok: {apk.name} contiene {CLASE}")


def main() -> int:
    if len(sys.argv) != 4:
        print("uso: comprobar_clases_release.py <apk-release> <mapping.txt> <apk-debug>")
        return 2
    exige_presencia_debug(Path(sys.argv[3]))
    exige_ausencia(Path(sys.argv[1]), Path(sys.argv[2]))
    return 0


if __name__ == "__main__":
    sys.exit(main())
