package pe.qapaq.qhawak.deteccion.recolector

import java.io.File
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test
import pe.qapaq.qhawak.deteccion.recolector.contrato.escribirObservacionApp
import pe.qapaq.qhawak.deteccion.recolector.contrato.escribirObservacionDispositivo
import pe.qapaq.qhawak.deteccion.recolector.modelo.Capacidad
import pe.qapaq.qhawak.deteccion.recolector.modelo.CapacidadServicio
import pe.qapaq.qhawak.deteccion.recolector.modelo.CategoriaNfc
import pe.qapaq.qhawak.deteccion.recolector.modelo.Certificados
import pe.qapaq.qhawak.deteccion.recolector.modelo.ConfiguracionServicio
import pe.qapaq.qhawak.deteccion.recolector.modelo.DetalleAccesibilidad
import pe.qapaq.qhawak.deteccion.recolector.modelo.DetalleAccesos
import pe.qapaq.qhawak.deteccion.recolector.modelo.DetalleNfc
import pe.qapaq.qhawak.deteccion.recolector.modelo.EstadoCapacidad
import pe.qapaq.qhawak.deteccion.recolector.modelo.EventoServicio
import pe.qapaq.qhawak.deteccion.recolector.modelo.Instalacion
import pe.qapaq.qhawak.deteccion.recolector.modelo.Lectura
import pe.qapaq.qhawak.deteccion.recolector.modelo.Motivo
import pe.qapaq.qhawak.deteccion.recolector.modelo.ObservacionApp
import pe.qapaq.qhawak.deteccion.recolector.modelo.ObservacionDispositivo
import pe.qapaq.qhawak.deteccion.recolector.modelo.Objetivo
import pe.qapaq.qhawak.deteccion.recolector.modelo.Origen
import pe.qapaq.qhawak.deteccion.recolector.modelo.Rasgo
import pe.qapaq.qhawak.deteccion.recolector.modelo.SenalDispositivo
import pe.qapaq.qhawak.deteccion.recolector.modelo.ServicioAccesibilidad
import pe.qapaq.qhawak.deteccion.recolector.modelo.valor

/** Los archivos de `contratos/v1/ejemplos/recolector` los lee también el motor, en su prueba `recolector`. */
class ContratoTest {
    private val ejemplos = File(System.getProperty("ejemplos") ?: "../../contratos/v1/ejemplos/recolector")

    @Test
    fun `una app completa produce el documento acordado`() {
        val certificados = Certificados.de(listOf("abc".toByteArray()))!!
        val app = ObservacionApp(
            paquete = "pe.ejemplo.app",
            versionCodigo = Lectura.Presente(Long.MAX_VALUE),
            etiqueta = Lectura.Presente("Comillas \" barra \\ salto \n ñ 😀 ‮"),
            certificados = Lectura.Presente(certificados),
            certificadosAnteriores = Certificados.de(listOf("antes".toByteArray()))!!.let { Lectura.Presente(it) },
            origen = Origen(
                Lectura.Presente("com.android.vending"), Lectura.Presente("com.android.shell"),
                Lectura.Presente(certificados), valor(true),
            ),
            capacidades = Capacidad.entries.associateWith {
                EstadoCapacidad(valor(true), valor(false), Lectura.NoComprobable(Motivo.RESTRINGIDO_POR_SISTEMA))
            },
            rasgos = Rasgo.entries.associateWith { valor(it.ordinal % 2 == 0) },
            detalle = DetalleAccesos(
                Lectura.Presente(
                    DetalleAccesibilidad(
                        listOf(
                            ServicioAccesibilidad(
                                valor(true),
                                Lectura.Presente(servicio(listOf("pe.ejemplo.banco", "pe.ejemplo.otra"))),
                                Lectura.Presente(servicio(null)),
                            ),
                        ),
                        omitidos = 3,
                    ),
                ),
                DetalleNfc(valor(true), Lectura.Presente(setOf(CategoriaNfc.OTROS, CategoriaNfc.PAGO)), valor(false)),
            ),
            instalacion = Instalacion(
                Instalacion.segundos(1_796_083_200_999), Instalacion.segundos(-1), Lectura.Presente(false),
            ),
        )
        comparar("app-completa.json", escribirObservacionApp(app))
    }

    @Test
    fun `una app ilegible produce el documento acordado`() {
        comparar(
            "app-ilegible.json",
            escribirObservacionApp(ObservacionApp.noComprobable("pe.ejemplo.app", Motivo.ERROR_LECTURA)),
        )
    }

    @Test
    fun `el telefono produce el documento acordado`() {
        val motivos = Motivo.entries
        val telefono = ObservacionDispositivo(
            26, Lectura.Presente("2026-10-05"),
            SenalDispositivo.entries.associateWith { Lectura.NoComprobable(motivos[it.ordinal % motivos.size]) },
        )
        comparar("dispositivo.json", escribirObservacionDispositivo(telefono))
    }

    private fun servicio(apps: List<String>?) = ConfiguracionServicio(
        CapacidadServicio.de(1 or 32), EventoServicio.de(0x20 or 0x40),
        Lectura.Presente(Objetivo.de(apps, Lectura.Presente(setOf("pe.ejemplo.banco")))),
        Lectura.NoComprobable(Motivo.VERSION_ANDROID),
    )

    private fun comparar(nombre: String, json: String) {
        assertTrue("debe ocupar una línea en ASCII", json.all { it in ' '..'~' })
        val archivo = File(ejemplos, nombre)
        if (System.getenv("REGENERAR_EJEMPLOS") == "1") archivo.writeText(json + "\n")
        assertEquals(archivo.readText().trimEnd(), json)
    }
}
