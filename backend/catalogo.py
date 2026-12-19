"""Catálogo Qapaq Qhawak para herramientas internas; no recibe inventarios."""
from argparse import ArgumentParser
from hashlib import sha256
from http.server import BaseHTTPRequestHandler, HTTPServer
from pathlib import Path
from urllib.parse import urlsplit
import json
import re
import sys

COLUMNAS = "paquete\tcategoria\tproducto\tfuente"
PAQUETE = re.compile(r"[a-zA-Z][a-zA-Z0-9_]*(?:\.[a-zA-Z][a-zA-Z0-9_]*)+")
CATEGORIAS = {"accesibilidad", "control_remoto"}
MAX_BYTES = 256_000


def canonico(datos):
    return (json.dumps(datos, sort_keys=True, ensure_ascii=False, separators=(",", ":")) + "\n").encode("utf-8")


def construir(origen):
    lineas = origen.split("\n")
    if lineas[-1] == "":
        lineas.pop()
    if len(lineas) < 2 or lineas[0] != COLUMNAS:
        raise ValueError("Encabezado incorrecto o catálogo vacío")
    entradas = []
    anterior = ""
    for fila in lineas[1:]:
        campos = fila.split("\t")
        if len(campos) != 4:
            raise ValueError("Número de columnas incorrecto")
        paquete, categoria, producto, fuente = campos
        url = urlsplit(fuente)
        if (
            not PAQUETE.fullmatch(paquete) or len(paquete) > 255 or paquete <= anterior
            or categoria not in CATEGORIAS or not producto.strip() or len(producto) > 256
            or any(ord(c) < 32 or ord(c) == 127 for c in producto + fuente)
            or url.scheme != "https" or not url.hostname or url.username is not None
            or url.password is not None or any(c.isspace() for c in fuente)
        ):
            raise ValueError("Entrada sin formato válido o fuera de orden")
        entradas.append(dict(paquete=paquete, categoria=categoria, producto=producto, fuente=fuente))
        anterior = paquete
    revision = sha256(canonico(entradas)).hexdigest()
    return {"esquema": 1, "revision": revision, "entradas": entradas}


def cargar(archivo):
    with archivo.open("rb") as f:
        datos = f.read(MAX_BYTES + 1)
    if len(datos) > MAX_BYTES:
        raise ValueError("Archivo demasiado grande")
    return construir(datos.decode("utf-8"))


class Servidor(HTTPServer):
    def __init__(self, puerto, catalogo):
        self.catalogo = canonico(catalogo)
        self.etag = '"' + sha256(self.catalogo).hexdigest() + '"'
        super().__init__(("127.0.0.1", puerto), Consulta)

    def get_request(self):
        conexion, direccion = super().get_request()
        conexion.settimeout(3)
        return conexion, direccion


class Consulta(BaseHTTPRequestHandler):
    protocol_version = "HTTP/1.0"

    def log_message(self, *_):
        # No se almacenan rutas, parámetros ni identificadores del cliente.
        pass

    def responder(self, codigo, cuerpo=None, etag=None, permitir=False):
        self.send_response(codigo)
        self.send_header("Cache-Control", "private, no-cache" if etag else "no-store")
        self.send_header("X-Content-Type-Options", "nosniff")
        if permitir:
            self.send_header("Allow", "GET, HEAD")
        if etag:
            self.send_header("ETag", etag)
        if cuerpo is not None:
            self.send_header("Content-Type", "application/json; charset=utf-8")
            self.send_header("Content-Length", str(len(cuerpo)))
        self.end_headers()
        if self.command != "HEAD" and cuerpo is not None:
            self.wfile.write(cuerpo)

    def do_GET(self):
        if (self.headers.get("Transfer-Encoding") is not None
                or (self.headers.get_all("Content-Length") or ["0"]) != ["0"]):
            self.responder(400, b'{"error":"cuerpo_no_admitido"}\n')
        elif self.path == "/healthz":
            self.responder(200, b'{"estado":"ok"}\n')
        elif self.path == "/v1/catalogo":
            etag = self.server.etag
            condiciones = {
                etiqueta.strip().removeprefix("W/")
                for campo in self.headers.get_all("If-None-Match", [])
                for etiqueta in campo.split(",")
            }
            if etag in condiciones or "*" in condiciones:
                self.responder(304, etag=etag)
            else:
                self.responder(200, self.server.catalogo, etag)
        else:
            self.responder(404, b'{"error":"ruta_no_encontrada"}\n')

    do_HEAD = do_GET

    def no_admitido(self):
        self.responder(405, b'{"error":"metodo_no_permitido"}\n', permitir=True)

    do_POST = do_PUT = do_PATCH = do_DELETE = do_OPTIONS = no_admitido


def main():
    parser = ArgumentParser(description=__doc__)
    parser.add_argument("modo", choices=("exportar", "servir"))
    parser.add_argument("--tsv", type=Path, required=True)
    parser.add_argument("--puerto", type=int, default=8080)
    args = parser.parse_args()
    try:
        catalogo = cargar(args.tsv)
        if args.modo == "exportar":
            sys.stdout.buffer.write(canonico(catalogo))
        else:
            with Servidor(args.puerto, catalogo) as servidor:
                print(f"Catálogo en http://127.0.0.1:{servidor.server_port}/v1/catalogo", file=sys.stderr)
                servidor.serve_forever()
    except KeyboardInterrupt:
        return 0
    except (OSError, ValueError, OverflowError):
        print("No se pudo preparar el catálogo o abrir el puerto.", file=sys.stderr)
        return 2
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
