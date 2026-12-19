import unittest
from http.client import HTTPConnection
from threading import Thread
import json

from backend.catalogo import COLUMNAS, Servidor, canonico, construir

BASE = (
    COLUMNAS + "\n"
    "org.test.primero\taccesibilidad\tPrueba á\thttps://example.org/a\n"
    "org.test.segundo\tcontrol_remoto\tPrueba b\thttps://example.org/b\n"
)


class Contrato(unittest.TestCase):
    def test_catalogo_determinista(self):
        primero = construir(BASE)
        segundo = construir(BASE.rstrip("\n"))
        self.assertEqual(canonico(primero), canonico(segundo))
        self.assertEqual(primero["esquema"], 1)
        self.assertEqual(len(primero["entradas"]), 2)
        self.assertNotEqual(primero["revision"], construir(BASE.replace("Prueba b", "Prueba 2"))["revision"])

    def test_catalogos_incompletos_o_ambiguos(self):
        for value in [
            COLUMNAS, BASE.replace("org.test.segundo", "org.test.primero"),
            BASE.replace("org.test.primero", "org.test.ultimo"),
            BASE.replace("https://", "http://"), BASE.replace("https://", "https://usuario@"),
            BASE.replace("Prueba b", "Prueba\tb"), BASE.replace("accesibilidad", "otro"),
            BASE.replace("Prueba b", "  "), BASE.replace("org.test.segundo", "segundo"),
        ]:
            with self.subTest(value=value), self.assertRaises(ValueError):
                construir(value)


class Servicio(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.servidor = Servidor(0, construir(BASE))
        cls.hilo = Thread(target=cls.servidor.serve_forever, daemon=True)
        cls.hilo.start()

    @classmethod
    def tearDownClass(cls):
        cls.servidor.shutdown()
        cls.servidor.server_close()
        cls.hilo.join()

    def consulta(self, metodo, ruta, headers=None, cuerpo=None):
        conn = HTTPConnection("127.0.0.1", self.servidor.server_port, timeout=2)
        try:
            conn.request(metodo, ruta, body=cuerpo, headers=headers or {})
            respuesta = conn.getresponse()
            return respuesta.status, dict(respuesta.getheaders()), respuesta.read()
        finally:
            conn.close()

    def test_salud_y_catalogo(self):
        self.assertEqual(self.consulta("GET", "/healthz")[0], 200)
        estado, cabeceras, cuerpo = self.consulta("GET", "/v1/catalogo")
        self.assertEqual(estado, 200)
        self.assertEqual(cabeceras["Cache-Control"], "private, no-cache")
        self.assertEqual(json.loads(cuerpo), construir(BASE))

    def test_head_y_cache_condicional(self):
        estado, headers, cuerpo = self.consulta("HEAD", "/v1/catalogo")
        self.assertEqual((estado, cuerpo), (200, b""))
        for etiqueta in [headers["ETag"], "W/" + headers["ETag"], "*"]:
            estado, _, cuerpo = self.consulta("GET", "/v1/catalogo", {"If-None-Match": etiqueta})
            self.assertEqual((estado, cuerpo), (304, b""))
        self.assertEqual(self.consulta("GET", "/v1/catalogo", {"If-None-Match": '"viejo"'})[0], 200)

    def test_solo_lectura_no_acepta_inventario(self):
        self.assertEqual(self.consulta("POST", "/v1/catalogo", cuerpo=b"[]")[0], 405)
        self.assertEqual(self.consulta("GET", "/v1/catalogo", cuerpo=b"[]")[0], 400)
        self.assertEqual(self.consulta("GET", "/v1/catalogo?paquete=personal")[0], 404)
        self.assertEqual(self.consulta("GET", "/v1/inventario")[0], 404)


if __name__ == "__main__":
    unittest.main()
