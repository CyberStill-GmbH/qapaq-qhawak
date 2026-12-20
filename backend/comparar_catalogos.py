"""Compara dos catálogos TSV de Qhawak localmente, sin modificar los archivos."""
from argparse import ArgumentParser
from pathlib import Path
import sys

from .catalogo import canonico, cargar


def comparar(anterior, nuevo):
    """Compara catálogos ya validados, por identificador de paquete exacto."""
    a = {entrada["paquete"]: entrada for entrada in anterior["entradas"]}
    n = {entrada["paquete"]: entrada for entrada in nuevo["entradas"]}
    altas = [n[p] for p in sorted(n.keys() - a.keys())]
    bajas = [a[p] for p in sorted(a.keys() - n.keys())]
    cambios = []
    for paquete in sorted(a.keys() & n.keys()):
        campos = {
            campo: {"anterior": a[paquete][campo], "nuevo": n[paquete][campo]}
            for campo in ("categoria", "producto", "fuente")
            if a[paquete][campo] != n[paquete][campo]
        }
        if campos:
            cambios.append({"paquete": paquete, "campos": campos})
    return {
        "esquema": 1,
        "revision_anterior": anterior["revision"],
        "revision_nueva": nuevo["revision"],
        "altas": altas,
        "bajas": bajas,
        "cambios": cambios,
    }


def main():
    parser = ArgumentParser(description=__doc__)
    parser.add_argument("--anterior", type=Path, required=True)
    parser.add_argument("--nuevo", type=Path, required=True)
    parser.add_argument("--fallar-si-cambia", action="store_true")
    args = parser.parse_args()
    for nombre, ruta in (("anterior", args.anterior), ("nuevo", args.nuevo)):
        try:
            catalogo = cargar(ruta)
        except (OSError, ValueError):
            print(f"No se pudo leer el catálogo {nombre} o no es válido.", file=sys.stderr)
            return 2
        if nombre == "anterior":
            anterior = catalogo
        else:
            nuevo = catalogo
    resultado = comparar(anterior, nuevo)
    sys.stdout.buffer.write(canonico(resultado))
    if args.fallar_si_cambia and any(resultado[k] for k in ("altas", "bajas", "cambios")):
        return 1
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
