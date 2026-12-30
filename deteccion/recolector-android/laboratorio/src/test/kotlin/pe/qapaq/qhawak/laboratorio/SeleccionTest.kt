package pe.qapaq.qhawak.laboratorio

import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test
import pe.qapaq.qhawak.deteccion.recolector.modelo.Capacidad
import pe.qapaq.qhawak.deteccion.recolector.modelo.EstadoCapacidad
import pe.qapaq.qhawak.deteccion.recolector.modelo.Lectura
import pe.qapaq.qhawak.deteccion.recolector.modelo.Motivo
import pe.qapaq.qhawak.deteccion.recolector.modelo.ObservacionApp
import pe.qapaq.qhawak.deteccion.recolector.modelo.Valor
import pe.qapaq.qhawak.deteccion.recolector.modelo.valor

class SeleccionTest {
    private val si: Valor = valor(true)
    private val no: Valor = valor(false)
    private val duda = Lectura.NoComprobable(Motivo.ERROR_LECTURA)
    private val nada = EstadoCapacidad(no, no, no)

    private fun app(paquete: String, instalador: String? = null, vararg accesos: Pair<Capacidad, EstadoCapacidad>): ObservacionApp {
        val base = ObservacionApp.noComprobable(paquete, Motivo.ERROR_LECTURA)
        return base.copy(
            capacidades = Capacidad.entries.associateWith { nada } + accesos,
            origen = base.origen.copy(instalador = instalador?.let { Lectura.Presente(it) } ?: Lectura.Ausente),
        )
    }

    private fun Seleccion?.nombres() = this?.apps?.map { it.paquete }

    @Test
    fun `solo salen las relevantes, las pedidas y quienes las instalaron`() {
        val enUso = EstadoCapacidad(si, si, si)
        val apps = listOf(
            app("con.accesibilidad", "tienda.a", Capacidad.ACCESIBILIDAD to enUso),
            app("con.administracion", null, Capacidad.ADMINISTRADOR to enUso),
            app("quiza.notificaciones", null, Capacidad.NOTIFICACIONES to EstadoCapacidad(si, duda, duda)),
            app("solo.declara", "tienda.b", Capacidad.ACCESIBILIDAD to EstadoCapacidad(si, no, no)),
            app("solo.sms", "tienda.b", Capacidad.SMS to enUso),
            app("pedida", "tienda.c"),
            app("tienda.a"), app("tienda.b"), app("tienda.c"), app("corriente"),
        )
        val seleccion = seleccionar(apps, setOf("pedida"))
        assertEquals(
            listOf("con.accesibilidad", "con.administracion", "quiza.notificaciones", "pedida", "tienda.a", "tienda.c"),
            seleccion.nombres(),
        )
        assertEquals(0, seleccion?.sinLeer)
    }

    @Test
    fun `si fallan las lecturas no sale el inventario, y se dice`() {
        val ilegibles = (1..300).map { ObservacionApp.noComprobable("app.n$it", Motivo.ERROR_LECTURA) }
        assertEquals(Seleccion(emptyList(), 300), seleccionar(ilegibles, emptySet()))
    }

    @Test
    fun `por encima del limite no se exporta nada`() {
        val enUso = EstadoCapacidad(si, si, si)
        val apps = (1..MAXIMO_EXPORTADAS).map { app("app.n$it", null, Capacidad.ACCESIBILIDAD to enUso) }
        assertEquals(MAXIMO_EXPORTADAS, seleccionar(apps, emptySet())?.apps?.size)
        assertNull(seleccionar(apps + app("una.mas"), setOf("una.mas")))
        // La que instaló a una relevante también cuenta.
        val conTienda = apps.drop(1) + app("app.con.tienda", "tienda", Capacidad.ACCESIBILIDAD to enUso) + app("tienda")
        assertNull(seleccionar(conTienda, emptySet()))
    }
}
