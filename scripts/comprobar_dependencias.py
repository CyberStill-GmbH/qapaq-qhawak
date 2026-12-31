#!/usr/bin/env python3
"""Comprueba dependencias permitidas entre módulos Android."""
from pathlib import Path
import re
import sys

RAIZ = Path(__file__).resolve().parents[1]
PROHIBIDO = []

def deps(build: Path) -> list[str]:
    texto = build.read_text(encoding="utf-8")
    return re.findall(r'project\("(:[^"]+)"\)', texto)

def main() -> int:
    reglas = {
        ":android:funcionalidades:": (":android:core:",),
        ":android:adaptadores:": (":android:core:puente-nucleo", ":android:core:pruebas"),
        ":android:core:": (),
    }
    errores = []
    for build in RAIZ.glob("android/**/build.gradle.kts"):
        modulo = ":" + build.parent.relative_to(RAIZ).as_posix().replace("/", ":")
        for dep in deps(build):
            if modulo.startswith(":android:funcionalidades:"):
                if not dep.startswith(":android:core:"):
                    errores.append(f"{modulo} no puede depender de {dep}")
            if modulo.startswith(":android:adaptadores:"):
                if dep.startswith(":android:funcionalidades:") or dep.startswith(":android:adaptadores:"):
                    errores.append(f"{modulo} no puede depender de {dep}")
            if dep.startswith(":deteccion:") and modulo != ":android:adaptadores:sistema-android":
                errores.append(f"{modulo} no puede depender de {dep}: el recolector solo se usa desde su adaptador")
            if modulo.startswith(":android:core:") and dep.startswith(":android:funcionalidades:"):
                errores.append(f"{modulo} no puede depender de {dep}")
            if modulo.startswith(":android:core:") and dep.startswith(":android:adaptadores:"):
                errores.append(f"{modulo} no puede depender de {dep}")
    if errores:
        print("\n".join(errores))
        return 1
    print("Dependencias entre módulos: ok")
    return 0

if __name__ == "__main__":
    sys.exit(main())
