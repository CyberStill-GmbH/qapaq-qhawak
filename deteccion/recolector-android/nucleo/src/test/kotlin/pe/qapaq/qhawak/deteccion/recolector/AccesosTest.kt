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
    fun `basta con que una de las dos fuentes lo muestre`() {
        for (enMarcha in listOf(con, sin, fallo)) {
            assertEquals(EstadoCapacidad(si, si, si), estadoPorLista(APP, si, con, enMarcha))
        }
        for (autorizados in listOf(con, sin, fallo)) {
            assertEquals(EstadoCapacidad(si, si, si), estadoPorLista(APP, fallo, autorizados, con))
        }
    }

    @Test
    fun `solo la falta de autorizacion prueba que esta inactivo`() {
        assertEquals(EstadoCapacidad(si, no, no), estadoPorLista(APP, si, sin, sin))
        assertEquals(EstadoCapacidad(si, no, no), estadoPorLista(APP, si, sin, fallo))
        assertEquals(EstadoCapacidad(si, fallo, fallo), estadoPorLista(APP, si, fallo, sin))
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
    fun `la gestion corporativa nunca se da por probada`() {
        assertEquals(no, gestionadaPorMdm(sin))
        assertEquals(restringido, gestionadaPorMdm(Lectura.Presente(setOf("pe.ejemplo.mdm"))))
        assertEquals(fallo, gestionadaPorMdm(fallo))
    }

    @Test
    fun `lee los paquetes de un ajuste y descarta lo que no lo es`() {
        assertEquals(setOf("a.b", "c.d", "e..f"), paquetesDeAjuste("a.b/.X:a.b/a.b.Y: c.d/.Z ::e..f/.X:../x"))
        assertEquals(emptySet<String>(), paquetesDeAjuste(null))
        assertEquals(emptySet<String>(), paquetesDeAjuste(""))
    }

    @Test
    fun `reconoce los nombres de paquete del contrato`() {
        listOf("android", "a.b", "com.x_y.Z9", ".com.evil", "com.evil..app", "a.").forEach { assertTrue(it, esPaquete(it)) }
        listOf("", "..", "1.2", "a b.c", "a.b\n", "a/b", "ñ.b", "a." + "b".repeat(255)).forEach {
            assertFalse(it, esPaquete(it))
        }
    }

    @Test
    fun `recorta la etiqueta sin partir caracteres`() {
        assertEquals("😀".repeat(200), recortarEtiqueta("😀".repeat(300)))
        assertEquals("a�b�", recortarEtiqueta("a\uD83Db\uDE00"))
        // Invisibles delante, para que el nombre quede fuera del recorte.
        assertEquals("Banco", recortarEtiqueta("\u200B".repeat(300) + "Ban\u00ADco"))
        assertEquals("👩\u200D💻", recortarEtiqueta("👩\u200D\u200D💻"))
        assertEquals("\u202Eocnab", recortarEtiqueta("\u202Eocnab"))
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

    @Test
    fun `lo concedido cuenta como declarado aunque no se pudiera leer`() {
        assertEquals(si, estadoSinActividad(fallo, si).declarado)
        assertEquals(fallo, estadoSinActividad(fallo, no).declarado)
    }
}
