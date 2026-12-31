package pe.qapaq.qhawak.core.puente

import uniffi.qhawak.abrirCasoFfi
import uniffi.qhawak.avanzarCasoFfi
import uniffi.qhawak.borrarCasoFfi
import uniffi.qhawak.borrarDatosFfi
import uniffi.qhawak.comprobarRetiradaFfi
import uniffi.qhawak.retomarCasoFfi

// Los tipos generados se nombran aquí para que ningún otro módulo conozca UniFFI.
typealias AlmacenPuente = uniffi.qhawak.AlmacenFfi
typealias ArchivoPuente = uniffi.qhawak.ArchivoFfi
typealias FalloArchivo = uniffi.qhawak.ErrorArchivoFfi.Fallo
typealias CanalPuente = uniffi.qhawak.CanalFfi
typealias CasoPuente = uniffi.qhawak.CasoFfi
typealias EventoPuente = uniffi.qhawak.EventoFfi
typealias QuienPuente = uniffi.qhawak.QuienFfi
typealias RespuestaPuente = uniffi.qhawak.RespuestaFfi
typealias RetiradaPuente = uniffi.qhawak.RetiradaFfi
typealias ComprobacionPuente = uniffi.qhawak.ComprobacionFfi

/** Los planes de respuesta. Ninguna pantalla los usa todavía. */
class CasosNucleo(private val almacen: AlmacenPuente) {
    /** [canales] son los de ayuda que Seguridad comprobó. Sin ninguno no hay planes. */
    suspend fun abrir(paquete: String, canales: List<CanalPuente>, aceptaGuardar: Boolean): CasoPuente =
        enNucleo { abrirCasoFfi(almacen, paquete, canales, aceptaGuardar) }

    suspend fun avanzar(paquete: String, evento: EventoPuente): CasoPuente =
        enNucleo { avanzarCasoFfi(almacen, paquete, evento) }

    /** Hay que llamarla después de una revisión. */
    suspend fun retomar(paquete: String): CasoPuente = enNucleo { retomarCasoFfi(almacen, paquete) }

    suspend fun borrar(paquete: String) = enNucleo { borrarCasoFfi(almacen, paquete) }

    /** Hay que llamarla después de una revisión posterior a la desinstalación. */
    suspend fun comprobarRetirada(paquete: String, retirada: RetiradaPuente): ComprobacionPuente =
        enNucleo { comprobarRetiradaFfi(almacen, paquete, retirada) }

    /** Lo recogido antes de [orden] ya no se guardará. */
    suspend fun borrarTodo(orden: Long) = enNucleo { borrarDatosFfi(almacen, orden.toULong()) }
}
