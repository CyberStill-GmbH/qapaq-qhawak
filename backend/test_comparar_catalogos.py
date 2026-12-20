from pathlib import Path
import json
import subprocess
import sys
from tempfile import TemporaryDirectory
import unittest

from backend.catalogo import COLUMNAS, construir
from backend.comparar_catalogos import comparar


def tsv(*filas):
    return COLUMNAS + "\n" + "\n".join("\t".join(fila) for fila in filas) + "\n"


A = tsv(
    ("org.test.baja", "accesibilidad", "Ya no", "https://example.org/baja"),
    ("org.test.cambio", "accesibilidad", "Nombre", "https://example.org/original"),
    ("org.test.igual", "control_remoto", "Igual", "https://example.org/igual"),
)
N = tsv(
    ("org.test.alta", "control_remoto", "Nueva", "https://example.org/alta"),
    ("org.test.cambio", "control_remoto", "Nombre", "https://example.org/actual"),
    ("org.test.igual", "control_remoto", "Igual", "https://example.org/igual"),
)


class Comparador(unittest.TestCase):
    def test_alta_baja_y_campos_que_cambiaron(self):
        anterior, nuevo = construir(A), construir(N)
        resultado = comparar(anterior, nuevo)
        self.assertEqual(resultado["revision_anterior"], anterior["revision"])
        self.assertEqual(resultado["revision_nueva"], nuevo["revision"])
        self.assertEqual([p["paquete"] for p in resultado["altas"]], ["org.test.alta"])
        self.assertEqual([p["paquete"] for p in resultado["bajas"]], ["org.test.baja"])
        self.assertEqual(resultado["cambios"], [{
            "paquete": "org.test.cambio",
            "campos": {
                "categoria": {"anterior": "accesibilidad", "nuevo": "control_remoto"},
                "fuente": {"anterior": "https://example.org/original", "nuevo": "https://example.org/actual"},
            },
        }])

    def test_paquete_distingue_mayusculas(self):
        resultado = comparar(construir(A), construir(A.replace(".baja", ".Baja")))
        self.assertEqual(resultado["altas"][0]["paquete"], "org.test.Baja")
        self.assertEqual(resultado["bajas"][0]["paquete"], "org.test.baja")
        self.assertEqual(resultado["cambios"], [])

    def consulta(self, nuevo, *flags):
        with TemporaryDirectory() as t:
            a, n = Path(t) / "a.tsv", Path(t) / "n.tsv"
            a.write_text(A, encoding="utf-8")
            n.write_text(nuevo, encoding="utf-8")
            return subprocess.run(
                [sys.executable, "-m", "backend.comparar_catalogos", "--anterior", str(a),
                 "--nuevo", str(n), *flags],
                capture_output=True, check=False,
            )

    def test_cli_determinista_y_puerta_de_revision(self):
        a = self.consulta(N)
        b = self.consulta(N, "--fallar-si-cambia")
        self.assertEqual((a.returncode, b.returncode), (0, 1))
        self.assertEqual(a.stdout, b.stdout)
        igual = self.consulta(A, "--fallar-si-cambia")
        self.assertEqual(igual.returncode, 0)
        d = json.loads(igual.stdout)
        self.assertEqual(d["revision_anterior"], d["revision_nueva"])
        self.assertTrue(all(d[k] == [] for k in ("altas", "bajas", "cambios")))

    def test_cli_invalido_no_produce_informe(self):
        for invalido in (N.replace("https://", "http://"), N + N.splitlines()[-1] + "\n"):
            r = self.consulta(invalido)
            self.assertEqual((r.returncode, r.stdout), (2, b""))
            self.assertIn(b"no es v", r.stderr)


if __name__ == "__main__":
    unittest.main()
