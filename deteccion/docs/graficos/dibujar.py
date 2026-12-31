"""Dibuja los gráficos de rendimiento desde `datos.json`. Con `--comprobar`, falla si alguno no está al día."""

import json
import sys
from html import escape
from pathlib import Path

AQUI = Path(__file__).parent
ANCHO, IZQUIERDA, DERECHA, ARRIBA, FILA = 720, 190, 110, 78, 30
ESTILO = (
    "text{font:13px system-ui,sans-serif;fill:#666}.t{font-size:16px;font-weight:600;fill:#191919}"
    ".v{fill:#191919}.f{fill:#fff}.l{stroke:#e7e7e7}.b{fill:#257de0}"
    "@media(prefers-color-scheme:dark){text{fill:#9c9c9c}.t,.v{fill:#efefef}.f{fill:#191919}"
    ".l{stroke:#303030}.b{fill:#338ced}}"
)


def cifra(valor: float, decimales: int) -> str:
    return f"{valor:.{decimales}f}".replace(".", ",")


def dibujar(datos: dict) -> str:
    filas, decimales = datos["filas"], datos["decimales"]
    escala = (ANCHO - IZQUIERDA - DERECHA) / datos["maximo"]
    fondo = ARRIBA + FILA * len(filas)
    alto = fondo + 34
    partes = [
        f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {ANCHO} {alto}" role="img" aria-labelledby="t d">',
        f'<title id="t">{escape(datos["titulo"])}</title><desc id="d">{escape(datos["alternativo"])}</desc>',
        f'<style>{ESTILO}</style><rect class="f" width="{ANCHO}" height="{alto}"/>',
        f'<text class="t" x="16" y="28">{escape(datos["titulo"])}</text>',
        f'<text x="16" y="50">{escape(datos["subtitulo"])}</text>',
    ]
    for marca in range(datos["marcas"] + 1):
        valor = datos["maximo"] * marca / datos["marcas"]
        x = IZQUIERDA + valor * escala
        partes.append(f'<line class="l" x1="{x:.1f}" y1="{ARRIBA - 8}" x2="{x:.1f}" y2="{fondo}"/>')
        partes.append(f'<text x="{x:.1f}" y="{fondo + 20}" text-anchor="middle">{cifra(valor, decimales)}</text>')
    for indice, (nombre, desde, hasta) in enumerate(filas):
        y = ARRIBA + FILA * indice + FILA / 2 - 4
        x, largo = IZQUIERDA + desde * escala, max((hasta - desde) * escala, 10)
        rango = cifra(desde, decimales) + ("" if desde == hasta else f" a {cifra(hasta, decimales)}")
        partes.append(f'<text x="{IZQUIERDA - 14}" y="{y + 4.5}" text-anchor="end">{escape(nombre)}</text>')
        partes.append(f'<rect class="b" x="{x:.1f}" y="{y - 5}" width="{largo:.1f}" height="10" rx="4"/>')
        partes.append(f'<text class="v" x="{x + largo + 8:.1f}" y="{y + 4.5}">{rango}</text>')
    return "\n".join([*partes, "</svg>", ""])


def main() -> int:
    atrasados = []
    for nombre, datos in json.loads((AQUI / "datos.json").read_text("utf-8")).items():
        archivo, nuevo = AQUI / f"{nombre}.svg", dibujar(datos)
        if "--comprobar" not in sys.argv:
            archivo.write_text(nuevo, "utf-8", newline="\n")
        elif not archivo.is_file() or archivo.read_text("utf-8") != nuevo:
            atrasados.append(archivo.name)
    if atrasados:
        print("No están al día:", ", ".join(atrasados))
    return bool(atrasados)


sys.exit(main())
