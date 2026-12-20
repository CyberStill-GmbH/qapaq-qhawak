package pe.qapaq.qhawak

import org.junit.Assert.assertEquals
import org.junit.Assert.assertFalse
import org.junit.Assert.assertNotNull
import org.junit.Assert.assertNull
import org.junit.Assert.assertTrue
import org.junit.Test

class RevisionYReporteTest {
    private val paquete = "pe.ejemplo.unaapp"
    private val version = "0123456789abcdef"

    @Test
    fun fn13_cadaSenalDeAppTieneMotivoYProximoPaso() {
        val hallazgos = listOf(
            servicioAccesibilidad("App", paquete, "Servicio", Marca.NINGUNA) to MotivoAlerta.ACCESIBILIDAD,
            oyenteNotificaciones("App", paquete, "Oyente", false, Marca.NINGUNA) to MotivoAlerta.NOTIFICACIONES,
            administrador("App", "$paquete/.Admin", paquete) to MotivoAlerta.ADMINISTRACION,
            controlRemoto("App", paquete) to MotivoAlerta.CONTROL_REMOTO,
            requireNotNull(origen("App", paquete, "pe.ejemplo.tienda")) to MotivoAlerta.ORIGEN
        )
        for ((hallazgo, motivo) in hallazgos) {
            assertEquals(Estado.REVISAR, hallazgo.estado)
            assertEquals(AlertaApp(paquete, motivo), hallazgo.alertaApp)
            assertTrue(motivo.paso.isNotBlank())
            assertNotNull(hallazgo.destino)
        }
    }

    @Test
    fun fn14_coberturaSeparaInventarioYCotejoYExplicaLoQueQuedaFuera() {
        val completa = describirCobertura(Cobertura(12, 12, true))
        assertTrue(completa.contains("Apps visibles consultadas: 12"))
        assertTrue(completa.contains("cotejadas con el catálogo: 12"))
        assertTrue(completa.contains("Otros perfiles"))
        assertTrue(completa.contains("No podemos contar las apps ocultas"))
        val sinMotor = describirCobertura(Cobertura(9, null, false))
        assertTrue(sinMotor.contains("consultadas: 9"))
        assertTrue(sinMotor.contains("catálogo: sin verificar"))
        assertTrue(describirCobertura(Cobertura(null, null, false)).contains("no se pudo verificar"))
    }

    @Test
    fun fn14_sinHallazgosNoOcultaIncertidumbreNiPrometeUnDispositivoLimpio() {
        assertEquals("Sin hallazgos en las apps y comprobaciones revisadas.",
            estadoDeRevision(Resumen(0, 0), Cobertura(4, 4, true)))
        assertTrue(estadoDeRevision(Resumen(0, 2), Cobertura(4, 4, true)).contains("sin verificar: 2"))
        for (cobertura in listOf(Cobertura(null, null, false), Cobertura(4, null, false),
                Cobertura(4, 3, true), Cobertura(0, 0, false))) {
            assertTrue(estadoDeRevision(Resumen(0, 0), cobertura).contains("Cobertura de apps incompleta"))
        }
        assertTrue(estadoDeRevision(Resumen(2, 1), Cobertura(4, 4, true)).contains("Señales para revisar: 2"))
    }

    @Test
    fun fn15_reporteIncluyeSoloPaqueteMotivoYVersionSinTextoDelInventario() {
        val h = requireNotNull(origen("Nombre privado", paquete, "pe.ejemplo.instalador"))
            .copy(detalle = "Otro paquete interno, usuario, identificador de dispositivo y fecha")
        val texto = requireNotNull(ReporteSeguridad.crear(h, version, true)).texto
        assertEquals(
            "Qapaq Qhawak | Reporte para Seguridad\n" +
                "App (paquete): $paquete\n" +
                "Señal: El instalador registrado por Android no es Google Play.\n" +
                "Catálogo incluido: $version\n" +
                AVISO_SENAL, texto)
        val degradado = requireNotNull(ReporteSeguridad.crear(h, version, false)).texto
        assertTrue(degradado.contains("No se pudo consultar el catálogo"))
        assertFalse(degradado.contains("Nombre privado"))
    }

    @Test
    fun fn15_noOfreceCompartirAjustesDelDispositivoNiResultadosSinVerificar() {
        val noCompartibles = listOf(
            bloqueoPantalla(false), vpn(true),
            servicioAccesibilidad("App", paquete, "Servicio", null),
            servicioAccesibilidad("App", paquete, "Servicio", Marca.ACCESIBILIDAD),
            oyenteNotificaciones("Sistema", paquete, "Oyente", true, Marca.NINGUNA),
            requireNotNull(origen("App", paquete, null)),
            controlRemoto("App", paquete).copy(estado = Estado.INFORMATIVO)
        )
        noCompartibles.forEach { assertNull(ReporteSeguridad.crear(it, version, true)) }
    }

    @Test
    fun fn15_rechazaCamposQuePodrianInsertarMultilineasOCaracteresDeControl() {
        for (paqueteInvalido in listOf("", "pe..app", "pe.app\npe.otra", "pe.app\u202e", "pe." + "a".repeat(253))) {
            assertNull(ReporteSeguridad.crear(controlRemoto("App", paqueteInvalido), version, true))
        }
        assertNull(ReporteSeguridad.crear(controlRemoto("App", paquete), "versión\notro campo", true))
    }
}
