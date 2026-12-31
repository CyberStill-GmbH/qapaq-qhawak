package pe.qapaq.qhawak.adaptadores.sistema

import android.content.Context
import java.io.IOException
import pe.qapaq.qhawak.core.puente.AlmacenPuente
import pe.qapaq.qhawak.core.puente.ArchivoPuente
import pe.qapaq.qhawak.core.puente.FalloArchivo
import pe.qapaq.qhawak.deteccion.recolector.AlmacenEnArchivo

/** Los archivos privados del motor. Android nunca los incluye en una copia de seguridad. */
class AlmacenesDeteccion(contexto: Context) : AlmacenPuente {
    private val carpeta = contexto.applicationContext.noBackupFilesDir

    override fun leer(archivo: ArchivoPuente): ByteArray? = conFallo { almacen(archivo).leer() }

    override fun guardar(archivo: ArchivoPuente, contenido: ByteArray) = conFallo { almacen(archivo).guardar(contenido) }

    override fun borrar(archivo: ArchivoPuente) = conFallo { almacen(archivo).borrar() }

    private fun almacen(archivo: ArchivoPuente) = when (archivo) {
        ArchivoPuente.LINEA_BASE -> AlmacenEnArchivo(carpeta)
        ArchivoPuente.CASOS -> AlmacenEnArchivo(carpeta, "casos.json")
    }

    /** El motivo no pasa al núcleo, porque podría citar una ruta. */
    private inline fun <T> conFallo(accion: () -> T): T = try {
        accion()
    } catch (_: IOException) {
        throw FalloArchivo()
    } catch (_: SecurityException) {
        throw FalloArchivo()
    }
}
