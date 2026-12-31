package pe.qapaq.qhawak.deteccion.recolector.android

import android.system.Os
import androidx.test.ext.junit.runners.AndroidJUnit4
import androidx.test.platform.app.InstrumentationRegistry
import java.io.File
import org.junit.Assert.assertArrayEquals
import org.junit.Assert.assertEquals
import org.junit.Assert.assertNull
import org.junit.Test
import org.junit.runner.RunWith

@RunWith(AndroidJUnit4::class)
class AlmacenAndroidTest {
    private val contexto = InstrumentationRegistry.getInstrumentation().targetContext

    @Test
    fun la_linea_base_queda_privada_y_fuera_de_las_copias() {
        val almacen = almacenLineaBaseAndroid(contexto)
        almacen.borrar()
        assertNull(almacen.leer())
        almacen.guardar(byteArrayOf(1, 2, 3))
        assertArrayEquals(byteArrayOf(1, 2, 3), almacen.leer())

        // Android excluye esta carpeta de las copias y transferencias, sin depender de las reglas de la app.
        assertEquals(File(contexto.dataDir, "no_backup"), contexto.noBackupFilesDir)
        val archivos = contexto.dataDir.walk().filter { it.name.startsWith("linea-base") }.toList()
        assertEquals(listOf(File(contexto.noBackupFilesDir, "linea-base.json")), archivos)
        val otros = Os.stat(archivos.single().path).st_mode and "007".toInt(8)
        assertEquals("ninguna otra app puede leerla", 0, otros)
        almacen.borrar()
        assertNull(almacen.leer())
    }
}
