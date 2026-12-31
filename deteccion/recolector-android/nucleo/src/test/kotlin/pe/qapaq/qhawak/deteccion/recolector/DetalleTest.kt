package pe.qapaq.qhawak.deteccion.recolector

import java.util.regex.Pattern
import org.junit.Assert.assertEquals
import org.junit.Assert.assertTrue
import org.junit.Test
import pe.qapaq.qhawak.deteccion.recolector.contrato.escribirObservacionApp
import pe.qapaq.qhawak.deteccion.recolector.modelo.CapacidadServicio
import pe.qapaq.qhawak.deteccion.recolector.modelo.ConfiguracionServicio
import pe.qapaq.qhawak.deteccion.recolector.modelo.DetalleAccesibilidad
import pe.qapaq.qhawak.deteccion.recolector.modelo.EventoServicio
import pe.qapaq.qhawak.deteccion.recolector.modelo.Lectura
import pe.qapaq.qhawak.deteccion.recolector.modelo.Motivo
import pe.qapaq.qhawak.deteccion.recolector.modelo.Objetivo
import pe.qapaq.qhawak.deteccion.recolector.modelo.ObservacionApp
import pe.qapaq.qhawak.deteccion.recolector.modelo.ServicioAccesibilidad
import pe.qapaq.qhawak.deteccion.recolector.modelo.recortado
import pe.qapaq.qhawak.deteccion.recolector.modelo.valor

class DetalleTest {
    private val instaladas = Lectura.Presente(setOf("a.b", "a.c", "a.d"))
    private val todoCabe = { _: DetalleAccesibilidad -> true }

    private fun configuracion(marcas: Int, apps: List<String>?) = Lectura.Presente(
        ConfiguracionServicio(
            CapacidadServicio.de(marcas), EventoServicio.de(0x40), Lectura.Presente(Objetivo.de(apps, instaladas)), valor(false),
        ),
    )

    private fun servicio(autorizado: Boolean, marcas: Int, apps: List<String>?) = ServicioAccesibilidad(
        valor(autorizado), configuracion(marcas, apps), if (autorizado) configuracion(marcas, apps) else Lectura.Ausente,
    )

    private fun observacion(detalle: DetalleAccesibilidad): String {
        val app = ObservacionApp.noComprobable("a".repeat(255), Motivo.RESTRINGIDO_POR_SISTEMA)
        return escribirObservacionApp(
            app.copy(
                etiqueta = Lectura.Presente("😀".repeat(200)),
                detalle = app.detalle.copy(accesibilidad = Lectura.Presente(detalle)),
            ),
        )
    }

    @Test
    fun `s02_r06 cada marca de Android tiene su nombre`() {
        assertEquals(CapacidadServicio.entries.toSet(), CapacidadServicio.de(1 or 2 or 8 or 16 or 32 or 64 or 128))
        assertEquals(emptySet<CapacidadServicio>(), CapacidadServicio.de(4))
        assertEquals(setOf(EventoServicio.TEXTO), EventoServicio.de(0x10))
        assertEquals(setOf(EventoServicio.VENTANA), EventoServicio.de(0x800))
        assertEquals(setOf(EventoServicio.OTROS), EventoServicio.de(1))
        assertEquals(EventoServicio.entries.toSet(), EventoServicio.de(-1, 1 shl 15))
        assertEquals(setOf(EventoServicio.ESCRITURA), EventoServicio.de(0, 1 shl 15))
        assertEquals(emptySet<EventoServicio>(), EventoServicio.de(0, 2))
    }

    @Test
    fun `s02_r07 sin lista o con una vacia son todas`() {
        assertEquals(Objetivo.Todas, Objetivo.de(null, instaladas))
        assertEquals(Objetivo.Todas, Objetivo.de(emptyList(), instaladas))
        // Un nombre vacío no coincide con ninguna app: no son todas.
        assertEquals(0, (Objetivo.de(listOf(""), instaladas) as Objetivo.Concretas).total)
    }

    @Test
    fun `s02_r07 separa la lista como Android`() {
        for (texto in listOf("a.b", "a.b,a.c", "a.b \t,\n a.c", " a.b , a.c ", "", ",", "a.b,,a.c", "a.b,,", " ", ",a.b")) {
            assertEquals("«$texto»", Pattern.compile("(\\s)*,(\\s)*").split(texto).toList(), Objetivo.separar(texto))
        }
    }

    @Test(timeout = 2000)
    fun `s02_r19 una lista de espacios no agota el tiempo`() {
        val espacios = " ".repeat(500_000)
        assertEquals(listOf(espacios), Objetivo.separar(espacios))
        assertEquals(2, Objetivo.separar("a.b$espacios,${espacios}a.c").size)
    }

    @Test
    fun `s02_r19 unidos ya no se sabe si alguno cambio en marcha`() {
        val unidos = DetalleAccesibilidad(List(40) { servicio(true, 1, null) }).recortado(todoCabe)
        val declarado = (unidos.servicios.single().manifiesto as Lectura.Presente).valor
        assertTrue(declarado.objetivo is Lectura.NoComprobable)
    }

    @Test
    fun `s02_r10 cuenta las apps y las instaladas`() {
        val objetivo = Objetivo.de(listOf("a.b", "a.c", "a.d", "x.y", "x.z", "x.z"), instaladas) as Objetivo.Concretas
        assertEquals(5, objetivo.total)
        assertEquals(Lectura.Presente(3), objetivo.instaladas)
        val sinLista = Objetivo.de(listOf("a.b"), Lectura.NoComprobable(Motivo.ERROR_LECTURA)) as Objetivo.Concretas
        assertTrue(sinLista.instaladas is Lectura.NoComprobable)
    }

    @Test
    fun `s02_r19 una lista larga dice cuantas son y no cuales`() {
        val objetivo = Objetivo.de(List(5000) { "a.n$it" } + "a.b", instaladas) as Objetivo.Concretas
        assertEquals(5001, objetivo.total)
        assertEquals(Lectura.Presente(1), objetivo.instaladas)
        assertTrue(objetivo.paquetes is Lectura.NoComprobable)
    }

    @Test
    fun `s02_r19 lo que cabe no se toca`() {
        val detalle = DetalleAccesibilidad(listOf(servicio(true, 1, listOf("a.b"))))
        assertEquals(detalle, detalle.recortado(todoCabe))
    }

    @Test
    fun `s02_r19 los senuelos no esconden el servicio autorizado`() {
        val larga = List(200) { "a.${"x".repeat(250)}$it" }
        val detalle = DetalleAccesibilidad(List(500) { servicio(false, 0, larga) } + servicio(true, 1 or 32, larga))
        val json = observacion(detalle)
        assertTrue("${json.length} bytes", json.length <= 64 * 1024)
        assertTrue(""""autorizado":{"estado":"presente"}""" in json)
        assertTrue(""""capacidades":["leer_ventana","gestos"]""" in json)
        assertEquals(1 + 501, Regex(""""autorizado"""").findAll(json).count() + omitidos(json) + 1)
    }

    @Test
    fun `s02_r19 si no caben los autorizados se unen sin perder lo que pueden hacer`() {
        val apps = List(40) { servicio(true, if (it == 39) 32 else 1, if (it == 20) null else listOf("a.b")) }
        val ilegible = apps[0].copy(enlazada = Lectura.NoComprobable(Motivo.RESTRINGIDO_POR_SISTEMA))
        val unidos = DetalleAccesibilidad(apps + ilegible).recortado(todoCabe)
        assertEquals(2, unidos.servicios.size)
        val enUso = (unidos.servicios[0].enlazada as Lectura.Presente).valor
        assertEquals(setOf(CapacidadServicio.LEER_VENTANA, CapacidadServicio.GESTOS), enUso.capacidades)
        assertEquals(Lectura.Presente(Objetivo.Todas), enUso.objetivo)
        assertTrue(unidos.servicios[1].enlazada is Lectura.NoComprobable)
        assertTrue(observacion(unidos).length <= 64 * 1024)
    }

    private fun omitidos(json: String) = Regex(""""omitidos":(\d+)""").find(json)!!.groupValues[1].toInt()
}
