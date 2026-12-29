package pe.qapaq.qhawak.deteccion.recolector

import org.junit.Assert.assertEquals
import org.junit.Test
import pe.qapaq.qhawak.deteccion.recolector.modelo.Capacidad
import pe.qapaq.qhawak.deteccion.recolector.modelo.EstadoCapacidad
import pe.qapaq.qhawak.deteccion.recolector.modelo.Instalacion
import pe.qapaq.qhawak.deteccion.recolector.modelo.Lectura
import pe.qapaq.qhawak.deteccion.recolector.modelo.Motivo
import pe.qapaq.qhawak.deteccion.recolector.modelo.ObservacionApp
import pe.qapaq.qhawak.deteccion.recolector.modelo.Rasgo
import pe.qapaq.qhawak.deteccion.recolector.modelo.valor

class ObservacionTest {
    private val duda = Lectura.NoComprobable(Motivo.ERROR_LECTURA)

    @Test
    fun `una fecha imposible no es un dato`() {
        assertEquals(Lectura.Presente(0L), Instalacion.segundos(999))
        for (mala in listOf(-1L, Long.MIN_VALUE, Long.MAX_VALUE, 32_503_680_000_000)) {
            assertEquals(duda, Instalacion.segundos(mala))
        }
    }

    @Test
    fun `s07_r10 de dos momentos solo queda lo que se vio`() {
        val leida = ObservacionApp.noComprobable("a.b", Motivo.ERROR_LECTURA).copy(
            versionCodigo = Lectura.Presente(1),
            capacidades = Capacidad.entries.associateWith { EstadoCapacidad(valor(true), valor(true), valor(false)) },
            rasgos = Rasgo.entries.associateWith { valor(true) },
        )
        val mezcla = leida.deDosMomentos()
        assertEquals(duda, mezcla.versionCodigo)
        assertEquals(setOf(EstadoCapacidad(valor(true), valor(true), duda)), mezcla.capacidades.values.toSet())
        val tranquilizan = setOf(Rasgo.APP_DEL_SISTEMA, Rasgo.INICIADOR_DEL_SISTEMA, Rasgo.GESTIONADA_POR_MDM)
        for ((rasgo, estado) in mezcla.rasgos) {
            assertEquals(if (rasgo in tranquilizan) duda else valor(true), estado)
        }
    }
}
