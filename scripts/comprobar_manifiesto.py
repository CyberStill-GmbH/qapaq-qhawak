#!/usr/bin/env python3
"""Comprueba INTERNET en el manifiesto fusionado de personal y gestionada."""
from pathlib import Path
import sys

RAIZ = Path(__file__).resolve().parents[1]

def fusionado(flavor: str) -> Path | None:
    base = RAIZ / "android/app/build/intermediates"
    candidatos = list(base.rglob(f"*{flavor}*debug*/AndroidManifest.xml"))
    candidatos += list((RAIZ / f"android/app/build/intermediates/merged_manifest/{flavor}Debug").rglob("AndroidManifest.xml"))
    candidatos += list((RAIZ / f"android/app/build/intermediates/merged_manifests/{flavor}Debug").rglob("AndroidManifest.xml"))
    for ruta in candidatos:
        if ruta.is_file() and "AndroidManifest.xml" in ruta.name:
            return ruta
    return None

def main() -> int:
    personal = fusionado("personal")
    gestionada = fusionado("gestionada")
    if personal is None or gestionada is None:
        print(f"No se encontró manifiesto fusionado. personal={personal} gestionada={gestionada}")
        return 1
    p = personal.read_text(encoding="utf-8")
    g = gestionada.read_text(encoding="utf-8")
    if "android.permission.INTERNET" in p:
        print(f"personal no debe declarar INTERNET: {personal}")
        return 1
    if "android.permission.INTERNET" not in g:
        print(f"gestionada debug debe declarar INTERNET: {gestionada}")
        return 1
    if "QUERY_ALL_PACKAGES" not in p or "QUERY_ALL_PACKAGES" not in g:
        print("Falta QUERY_ALL_PACKAGES en el manifiesto fusionado")
        return 1
    print(f"Manifiesto fusionado ok\n personal={personal}\n gestionada={gestionada}")
    return 0

if __name__ == "__main__":
    sys.exit(main())
