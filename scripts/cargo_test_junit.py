#!/usr/bin/env python3
"""Ejecuta cargo test y escribe un informe JUnit con nombre y resultado."""
from pathlib import Path
import subprocess
import sys
import xml.etree.ElementTree as ET

RAIZ = Path(__file__).resolve().parents[1]
SALIDA = RAIZ / "entregables" / "informes" / "cargo-test.xml"


def main() -> int:
    proc = subprocess.run(
        ["cargo", "test", "--locked", "--manifest-path", "nucleo/Cargo.toml", "--", "--test-threads=1"],
        cwd=RAIZ,
        text=True,
        capture_output=True,
    )
    sys.stdout.write(proc.stdout)
    sys.stderr.write(proc.stderr)
    casos = []
    for linea in proc.stdout.splitlines():
        if not linea.startswith("test "):
            continue
        if " ... " not in linea:
            continue
        nombre, resultado = linea[5:].rsplit(" ... ", 1)
        casos.append((nombre.strip(), resultado.strip()))
    suite = ET.Element(
        "testsuite",
        name="cargo-test",
        tests=str(len(casos)),
        failures=str(sum(1 for _, r in casos if r != "ok")),
    )
    for nombre, resultado in casos:
        caso = ET.SubElement(suite, "testcase", name=nombre, classname="cargo")
        if resultado != "ok":
            ET.SubElement(caso, "failure", message=resultado)
    SALIDA.parent.mkdir(parents=True, exist_ok=True)
    ET.ElementTree(suite).write(SALIDA, encoding="utf-8", xml_declaration=True)
    print(f"Informe cargo: {SALIDA}")
    return proc.returncode


if __name__ == "__main__":
    sys.exit(main())
