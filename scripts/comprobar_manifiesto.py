#!/usr/bin/env python3
"""Comprueba INTERNET, depuración y exclusión de copias en manifiestos fusionados."""
from pathlib import Path
import sys
import xml.etree.ElementTree as ET

RAIZ = Path(__file__).resolve().parents[1]
ANDROID = "{http://schemas.android.com/apk/res/android}"
DOMINIOS = {"root", "file", "database", "sharedpref", "external"}


def fusionado(flavor: str, tipo: str) -> Path | None:
    base = RAIZ / "android/app/build/intermediates"
    patrones = [
        f"merged_manifest/{flavor}{tipo.capitalize()}",
        f"merged_manifests/{flavor}{tipo.capitalize()}",
    ]
    candidatos: list[Path] = []
    for patron in patrones:
        candidatos += list((base / patron).rglob("AndroidManifest.xml"))
    if not candidatos:
        candidatos = [
            ruta
            for ruta in base.rglob("AndroidManifest.xml")
            if f"{flavor}{tipo.capitalize()}" in str(ruta) or f"{flavor}{tipo}" in str(ruta).lower()
        ]
    for ruta in candidatos:
        if ruta.is_file():
            return ruta
    return None


def aplicacion(manifiesto: Path) -> ET.Element:
    raiz = ET.parse(manifiesto).getroot()
    app = raiz.find("application")
    if app is None:
        raise SystemExit(f"Sin application en {manifiesto}")
    return app


def permisos(manifiesto: Path) -> set[str]:
    raiz = ET.parse(manifiesto).getroot()
    return {
        nodo.get(f"{ANDROID}name", "")
        for nodo in raiz.findall("uses-permission")
    }


def depurable(app: ET.Element) -> bool:
    valor = app.get(f"{ANDROID}debuggable")
    return valor in {"true", "True"}


def exige_backup(app: ET.Element, manifiesto: Path) -> None:
    if app.get(f"{ANDROID}allowBackup") != "false":
        raise SystemExit(f"allowBackup debe ser false: {manifiesto}")
    if not app.get(f"{ANDROID}dataExtractionRules"):
        raise SystemExit(f"Falta dataExtractionRules: {manifiesto}")
    if not app.get(f"{ANDROID}fullBackupContent"):
        raise SystemExit(f"Falta fullBackupContent: {manifiesto}")


def xml_fuente(nombre: str) -> Path:
    return RAIZ / "android/app/src/main/res/xml" / nombre


def exige_exclusion_total() -> None:
    extraccion = ET.parse(xml_fuente("data_extraction_rules.xml")).getroot()
    for seccion in ("cloud-backup", "device-transfer"):
        nodo = extraccion.find(seccion)
        if nodo is None:
            raise SystemExit(f"Falta {seccion} en data_extraction_rules.xml")
        dominios = {hijo.get("domain") for hijo in nodo.findall("exclude")}
        if not DOMINIOS <= dominios:
            raise SystemExit(f"{seccion} no excluye todos los dominios: {sorted(dominios)}")
        if nodo.findall("include"):
            raise SystemExit(f"{seccion} no debe incluir datos")
    respaldo = ET.parse(xml_fuente("backup_rules.xml")).getroot()
    dominios = {hijo.get("domain") for hijo in respaldo.findall("exclude")}
    if not DOMINIOS <= dominios:
        raise SystemExit(f"backup_rules no excluye todos los dominios: {sorted(dominios)}")
    if any(hijo.get("path") != "." for hijo in respaldo.findall("exclude")):
        raise SystemExit("backup_rules debe excluir path='.' en cada dominio")


def main() -> int:
    exige_exclusion_total()
    variantes = [
        ("personal", "debug", False, True),
        ("gestionada", "debug", True, True),
        ("personal", "release", False, False),
    ]
    for flavor, tipo, internet, debug in variantes:
        ruta = fusionado(flavor, tipo)
        if ruta is None:
            print(f"No se encontró manifiesto fusionado de {flavor}{tipo}")
            return 1
        app = aplicacion(ruta)
        tiene_internet = "android.permission.INTERNET" in permisos(ruta)
        if tiene_internet != internet:
            print(f"{flavor}{tipo} INTERNET={tiene_internet}, se esperaba {internet}: {ruta}")
            return 1
        if depurable(app) != debug:
            print(f"{flavor}{tipo} debuggable={depurable(app)}, se esperaba {debug}: {ruta}")
            return 1
        if "android.permission.QUERY_ALL_PACKAGES" not in permisos(ruta):
            print(f"Falta QUERY_ALL_PACKAGES en {ruta}")
            return 1
        exige_backup(app, ruta)
        print(f"Manifiesto {flavor}{tipo} ok: {ruta}")
    return 0


if __name__ == "__main__":
    sys.exit(main())
