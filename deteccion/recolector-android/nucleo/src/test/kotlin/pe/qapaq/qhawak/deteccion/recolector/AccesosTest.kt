package pe.qapaq.qhawak.deteccion.recolector

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test
import pe.qapaq.qhawak.deteccion.recolector.modelo.Certificados
import pe.qapaq.qhawak.deteccion.recolector.modelo.EstadoCapacidad
import pe.qapaq.qhawak.deteccion.recolector.modelo.Lectura
import pe.qapaq.qhawak.deteccion.recolector.modelo.Motivo
import pe.qapaq.qhawak.deteccion.recolector.modelo.esPaquete
import pe.qapaq.qhawak.deteccion.recolector.modelo.estadoAccesibilidad
import pe.qapaq.qhawak.deteccion.recolector.modelo.estadoPorLista
import pe.qapaq.qhawak.deteccion.recolector.modelo.estadoSinActividad
import pe.qapaq.qhawak.deteccion.recolector.modelo.gestionadaPorMdm
import pe.qapaq.qhawak.deteccion.recolector.modelo.paquetesDeAjuste
import pe.qapaq.qhawak.deteccion.recolector.modelo.recortarEtiqueta
import pe.qapaq.qhawak.deteccion.recolector.modelo.valor

class AccesosTest {
    private val si = valor(true)
    private val no = valor(false)
    private val fallo = Lectura.NoComprobable(Motivo.ERROR_LECTURA)
    private val restringido = Lectura.NoComprobable(Motivo.RESTRINGIDO_POR_SISTEMA)
    private val con = Lectura.Presente(setOf(APP))
    private val sin = Lectura.Presente(emptySet<String>())

    @Test
    fun `un servicio de accesibilidad en marcha esta activo aunque falle la otra lectura`() {
        for (autorizados in listOf(con, sin, fallo)) {
            assertEquals(EstadoCapacidad(si, si, si), estadoAccesibilidad(APP, fallo, autorizados, con))
        }
    }

    @Test
    fun `autorizado y ausente de la lista en marcha no cuenta como inactivo`() {
        assertEquals(EstadoCapacidad(si, si, restringido), estadoAccesibilidad(APP, si, con, sin))
        assertEquals(EstadoCapacidad(si, si, fallo), estadoAccesibilidad(APP, si, con, fallo))
    }

    @Test
    fun `solo la falta de autorizacion prueba que esta inactivo`() {
        assertEquals(EstadoCapacidad(si, no, no), estadoAccesibilidad(APP, si, sin, sin))
        assertEquals(EstadoCapacidad(si, no, no), estadoAccesibilidad(APP, si, sin, fallo))
        assertEquals(EstadoCapacidad(si, fallo, fallo), estadoAccesibilidad(APP, si, fallo, sin))
    }

    @Test
    fun `una lista ilegible deja sin comprobar notificaciones y administracion`() {
        assertEquals(EstadoCapacidad(si, si, si), estadoPorLista(APP, fallo, con))
        assertEquals(EstadoCapacidad(si, no, no), estadoPorLista(APP, si, sin))
        assertEquals(EstadoCapacidad(si, fallo, fallo), estadoPorLista(APP, si, fallo))
    }

    @Test
    fun `concedido no prueba que se este usando`() {
        assertEquals(restringido, estadoSinActividad(si, si).activo)
        assertEquals(no, estadoSinActividad(si, no).activo)
        assertEquals(fallo, estadoSinActividad(si, fallo).activo)
    }

    @Test
    fun `la gestion corporativa solo descarta reglas cuando esta probada`() {
        val duena = Lectura.Presente(setOf("pe.ejemplo.mdm"))
        val porMdm = Lectura.Presente("pe.ejemplo.mdm")
        val porOtra = Lectura.Presente("pe.ejemplo.tienda")
        assertEquals(si, gestionadaPorMdm(APP, duena, porMdm))
        assertEquals(si, gestionadaPorMdm("pe.ejemplo.mdm", duena, fallo))
        assertEquals(restringido, gestionadaPorMdm(APP, duena, porOtra))
        assertEquals(restringido, gestionadaPorMdm(APP, duena, Lectura.Ausente))
        assertEquals(fallo, gestionadaPorMdm(APP, duena, fallo))
        assertEquals(fallo, gestionadaPorMdm(APP, fallo, porMdm))
        assertEquals(no, gestionadaPorMdm(APP, sin, fallo))
    }

    @Test
    fun `lee los paquetes de un ajuste y descarta lo que no lo es`() {
        assertEquals(setOf("a.b", "c.d"), paquetesDeAjuste("a.b/.X:a.b/a.b.Y: c.d/.Z ::basura:../x"))
        assertEquals(emptySet<String>(), paquetesDeAjuste(null))
        assertEquals(emptySet<String>(), paquetesDeAjuste(""))
    }

    @Test
    fun `reconoce los nombres de paquete del contrato`() {
        listOf("android", "a.b", "com.x_y.Z9").forEach { assertTrue(it, esPaquete(it)) }
        listOf("", "shell", "a.", "a.9b", "a b.c", "a.b\n", "a." + "b".repeat(255)).forEach {
            assertFalse(it, esPaquete(it))
        }
    }

    @Test
    fun `recorta la etiqueta sin partir caracteres`() {
        assertEquals("😀".repeat(200), recortarEtiqueta("😀".repeat(300)))
        assertEquals("a�b�", recortarEtiqueta("a\uD83Db\uDE00"))
    }

    @Test
    fun `sin certificados o con demasiados no hay dato`() {
        assertNull(Certificados.de(emptyList()))
        assertNull(Certificados.de(List(17) { byteArrayOf(it.toByte()) }))
        val uno = Certificados.de(listOf("abc".toByteArray(), "abc".toByteArray()))!!
        // Vectores públicos de SHA-256 y SHA-1 para «abc».
        assertEquals(listOf("ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad"), uno.sha256)
        assertEquals(listOf("a9993e364706816aba3e25717850c26c9cd0d89d"), uno.sha1)
    }

    private companion object {
        const val APP = "pe.ejemplo.app"
    }
}
