package pe.qapaq.qhawak.deteccion.recolector

import java.io.File
import java.io.FileNotFoundException
import java.io.FileOutputStream
import java.io.IOException
import java.nio.file.Files
import java.nio.file.StandardCopyOption

/**
 * Guarda la línea base, o lo que diga [nombre], en un archivo de [carpeta], que debe ser privada de la app y quedar fuera de las copias.
 *
 * Escribe en un archivo aparte y lo renombra. Si el teléfono se apaga a mitad, queda la versión anterior entera. Se puede
 * usar desde varios hilos, pero solo desde un proceso.
 */
public class AlmacenEnArchivo(private val carpeta: File, nombre: String = "linea-base.json") : AlmacenLineaBase {
    private val archivo = File(carpeta, nombre)
    private val nuevo = File(carpeta, "$nombre.nuevo")

    override fun leer(): ByteArray? = synchronized(CERROJO) {
        val entrada = try {
            archivo.inputStream()
        } catch (error: FileNotFoundException) {
            // La misma excepción avisa de que falta el archivo y de que no se pudo abrir.
            if (archivo.exists() || !carpeta.isDirectory) throw error
            return null
        }
        // Lee un byte más que el máximo para que el núcleo note el exceso sin cargar el archivo entero.
        entrada.use { flujo ->
            val contenido = ByteArray(MAXIMO_BYTES + 1)
            var leidos = 0
            while (leidos < contenido.size) {
                val n = flujo.read(contenido, leidos, contenido.size - leidos)
                if (n < 0) break
                leidos += n
            }
            contenido.copyOf(leidos)
        }
    }

    override fun guardar(contenido: ByteArray) {
        if (contenido.size > MAXIMO_BYTES) throw IOException("el archivo supera el máximo")
        synchronized(CERROJO) {
            try {
                FileOutputStream(nuevo).use {
                    it.write(contenido)
                    it.fd.sync()
                }
                Files.move(nuevo.toPath(), archivo.toPath(), StandardCopyOption.ATOMIC_MOVE)
            } finally {
                Files.deleteIfExists(nuevo.toPath())
            }
        }
    }

    override fun borrar() {
        synchronized(CERROJO) {
            Files.deleteIfExists(nuevo.toPath())
            Files.deleteIfExists(archivo.toPath())
        }
    }

    private companion object {
        /** Común a todas las instancias, porque comparten el archivo. */
        val CERROJO = Any()

        /** El mismo máximo que el núcleo. */
        const val MAXIMO_BYTES = 8 * 1024 * 1024
    }
}
