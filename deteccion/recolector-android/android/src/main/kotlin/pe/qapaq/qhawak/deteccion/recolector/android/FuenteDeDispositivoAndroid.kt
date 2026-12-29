package pe.qapaq.qhawak.deteccion.recolector.android

import android.Manifest
import android.annotation.SuppressLint
import android.app.KeyguardManager
import android.content.Context
import android.content.pm.PackageManager
import android.net.ConnectivityManager
import android.net.NetworkCapabilities
import android.os.Build
import android.os.UserManager
import android.provider.Settings
import java.io.File
import java.security.KeyStore
import java.time.LocalDate
import pe.qapaq.qhawak.deteccion.recolector.FuenteDeDispositivo
import pe.qapaq.qhawak.deteccion.recolector.modelo.Lectura
import pe.qapaq.qhawak.deteccion.recolector.modelo.Motivo
import pe.qapaq.qhawak.deteccion.recolector.modelo.ObservacionDispositivo
import pe.qapaq.qhawak.deteccion.recolector.modelo.SenalDispositivo
import pe.qapaq.qhawak.deteccion.recolector.modelo.Valor
import pe.qapaq.qhawak.deteccion.recolector.modelo.valor

/** Lee el estado del teléfono, sin ningún identificador. */
public class FuenteDeDispositivoAndroid(context: Context) : FuenteDeDispositivo {
    private val contexto = context.applicationContext

    override fun observar(): ObservacionDispositivo = ObservacionDispositivo(
        nivelApi = Build.VERSION.SDK_INT,
        parcheSeguridad = parche(Build.VERSION.SECURITY_PATCH),
        senales = SenalDispositivo.entries.associateWith(::leerSenal),
    )

    private fun leerSenal(senal: SenalDispositivo): Valor = when (senal) {
        SenalDispositivo.DEPURACION_USB -> ajuste(Settings.Global.ADB_ENABLED, OCULTA_DEPURACION)
        SenalDispositivo.OPCIONES_DESARROLLADOR ->
            ajuste(Settings.Global.DEVELOPMENT_SETTINGS_ENABLED, OCULTA_DEPURACION)
        SenalDispositivo.DEPURACION_INALAMBRICA ->
            if (Build.VERSION.SDK_INT < Build.VERSION_CODES.R) Lectura.NoComprobable(Motivo.VERSION_ANDROID)
            else ajuste("adb_wifi_enabled", OCULTA_DEPURACION)
        SenalDispositivo.SIN_BLOQUEO_PANTALLA ->
            leerLectura { valor(!contexto.getSystemService(KeyguardManager::class.java).isDeviceSecure) }
        SenalDispositivo.VPN_EN_RED_ACTIVA -> vpn()
        SenalDispositivo.INDICIOS_ROOT -> root()
        SenalDispositivo.CERTIFICADOS_ANADIDOS -> soloEstePerfil(certificadosAnadidos())
        SenalDispositivo.CON_ADMINISTRACION -> soloEstePerfil(
            contexto.administradoras().leerDe { valor(it.isNotEmpty()) },
        )
    }

    /**
     * Un cero no vale desde [dudosoDesde], porque Android lo devuelve también con el ajuste activado. Un valor que
     * falta tampoco prueba que esté desactivado.
     */
    private fun ajuste(nombre: String, dudosoDesde: Int): Valor = leerLectura {
        when (Settings.Global.getString(contexto.contentResolver, nombre)) {
            "1" -> valor(true)
            "0" ->
                if (Build.VERSION.SDK_INT < dudosoDesde) Lectura.Ausente
                else Lectura.NoComprobable(Motivo.RESTRINGIDO_POR_SISTEMA)
            else -> Lectura.NoComprobable(Motivo.RESTRINGIDO_POR_SISTEMA)
        }
    }

    @SuppressLint("MissingPermission") // La biblioteca no lo declara. Si la app tampoco, consta que falta.
    private fun vpn(): Valor {
        val permiso = Manifest.permission.ACCESS_NETWORK_STATE
        if (contexto.checkSelfPermission(permiso) != PackageManager.PERMISSION_GRANTED) {
            return Lectura.NoComprobable(Motivo.PERMISO_FALTANTE)
        }
        return leerLectura {
            val redes = contexto.getSystemService(ConnectivityManager::class.java)
            val activa = redes.activeNetwork?.let(redes::getNetworkCapabilities)
            if (activa == null) Lectura.NoComprobable(Motivo.RESTRINGIDO_POR_SISTEMA)
            else valor(activa.hasTransport(NetworkCapabilities.TRANSPORT_VPN))
        }
    }

    /** Solo si hay alguno. Ni su nombre ni su contenido: podrían decir de qué empresa es. */
    private fun certificadosAnadidos(): Valor = leerLectura {
        val almacen = KeyStore.getInstance("AndroidCAStore").apply { load(null) }
        valor(hayAnadidos(almacen.aliases().asSequence()))
    }

    /** Lo del otro perfil no se ve. Si hay uno, no encontrar nada en este no permite descartarlo. */
    private fun soloEstePerfil(leido: Valor): Valor {
        return enEstePerfil(leido, leer { contexto.getSystemService(UserManager::class.java).userProfiles.size })
    }

    /** No encontrar indicios no prueba nada: el root actual se oculta. Por eso nunca responde «ausente». */
    private fun root(): Valor = leerLectura {
        val hay = Build.TAGS?.contains("test-keys") == true || RUTAS_SU.any { File(it).exists() }
        if (hay) valor(true) else Lectura.NoComprobable(Motivo.RESTRINGIDO_POR_SISTEMA)
    }

    internal companion object {
        fun enEstePerfil(leido: Valor, perfiles: Lectura<Int>): Valor =
            if (leido !is Lectura.Ausente || perfiles == Lectura.Presente(1)) leido
            else Lectura.NoComprobable(Motivo.RESTRINGIDO_POR_SISTEMA)

        /** Android antepone «user:» a los que añadió la persona o la empresa. Los suyos empiezan por «system:». */
        fun hayAnadidos(nombres: Sequence<String>): Boolean = nombres.any { it.startsWith("user:") }

        /** Según AOSP, Android 17 puede devolver cero a las apps con el ajuste activado. */
        private const val OCULTA_DEPURACION = 37
        private val RUTAS_SU =
            listOf("/system/bin/su", "/system/xbin/su", "/sbin/su", "/vendor/bin/su", "/su/bin/su", "/data/local/xbin/su")
        private val FECHA = Regex("2\\d{3}-\\d{2}-\\d{2}")

        fun parche(texto: String?): Lectura<String> = leerLectura {
            require(texto != null && FECHA.matches(texto))
            LocalDate.parse(texto) // Falla si el día no existe.
            Lectura.Presente(texto)
        }
    }
}
