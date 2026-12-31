package pe.qapaq.qhawak.deteccion.recolector.android

import android.Manifest.permission
import android.accessibilityservice.AccessibilityService
import android.annotation.SuppressLint
import android.app.AppOpsManager
import android.app.admin.DeviceAdminReceiver
import android.content.Intent
import android.content.pm.ApplicationInfo
import android.content.pm.PackageInfo
import android.content.pm.PackageManager
import android.content.pm.SigningInfo
import android.graphics.Bitmap
import android.graphics.Canvas
import android.graphics.Color
import android.graphics.drawable.AdaptiveIconDrawable
import android.graphics.drawable.Drawable
import android.net.VpnService
import android.nfc.cardemulation.HostApduService
import android.nfc.cardemulation.OffHostApduService
import android.os.Build
import android.os.PowerManager
import android.service.notification.NotificationListenerService
import android.view.inputmethod.InputMethod
import pe.qapaq.qhawak.deteccion.recolector.modelo.Capacidad
import pe.qapaq.qhawak.deteccion.recolector.modelo.Certificados
import pe.qapaq.qhawak.deteccion.recolector.modelo.EstadoCapacidad
import pe.qapaq.qhawak.deteccion.recolector.modelo.Instalacion
import pe.qapaq.qhawak.deteccion.recolector.modelo.Lectura
import pe.qapaq.qhawak.deteccion.recolector.modelo.Motivo
import pe.qapaq.qhawak.deteccion.recolector.modelo.ObservacionApp
import pe.qapaq.qhawak.deteccion.recolector.modelo.Origen
import pe.qapaq.qhawak.deteccion.recolector.modelo.Rasgo
import pe.qapaq.qhawak.deteccion.recolector.modelo.Valor
import pe.qapaq.qhawak.deteccion.recolector.modelo.Visible
import pe.qapaq.qhawak.deteccion.recolector.modelo.esPaquete
import pe.qapaq.qhawak.deteccion.recolector.modelo.estadoPorLista
import pe.qapaq.qhawak.deteccion.recolector.modelo.estadoSinActividad
import pe.qapaq.qhawak.deteccion.recolector.modelo.gestionadaPorMdm
import pe.qapaq.qhawak.deteccion.recolector.modelo.recortarEtiqueta
import pe.qapaq.qhawak.deteccion.recolector.modelo.transformar
import pe.qapaq.qhawak.deteccion.recolector.modelo.valor

/** Lee una app cada vez. */
internal class LectorDeApp(
    private val paquetes: PackageManager,
    private val operaciones: AppOpsManager,
    private val energia: PowerManager,
    private val estado: EstadoGlobal,
    private val etiquetas: Boolean,
    private val iconos: Boolean,
) {
    /** Apps instaladas, si la lista es completa. */
    var instaladas: Lectura<Set<String>> = Lectura.NoComprobable(Motivo.ERROR_LECTURA)

    private val detalles = LectorDeDetalle(paquetes, estado)

    /** Un usuario compartido puede tener cien apps del sistema: se lee una vez. */
    private val pedidosPorUsuario = mutableMapOf<Int, Lectura<Set<String>>>()

    /** Si se actualiza mientras se lee, se repite una vez: mezclar datos de dos versiones podría esconder algo. */
    fun leer(paquete: String): ObservacionApp? {
        var ultima: ObservacionApp? = null
        repeat(2) {
            // Si desaparece a mitad, puede que solo se esté reemplazando: lo que se vio no se pierde.
            val leida = leerUnaVez(paquete) ?: return ultima?.deDosMomentos()
            if (leida.sello == leer { paquetes.getPackageInfo(paquete, 0) }.transformar(::sello)) return leida.app
            ultima = leida.app
        }
        return ultima?.deDosMomentos()
    }

    private class Leida(val app: ObservacionApp, val sello: Lectura<Pair<Long?, Long>>)

    private fun sello(info: PackageInfo) = version(info) to info.lastUpdateTime

    /**
     * Cada dato se pide por separado. Una app puede declarar tanto que una respuesta no quepa, y entonces solo debe
     * faltar esa. Lo que se sabe por las listas globales se conserva siempre.
     */
    private fun leerUnaVez(paquete: String): Leida? {
        if (!esApp(paquete)) return null
        val info = leer { paquetes.getPackageInfo(paquete, 0) }
        val app = info.dato { it.applicationInfo }
        val uid = leer { paquetes.getPackageUid(paquete, 0) }
        val pedidos = permisosPedidos(paquete, info, uid)
        val declarados = leer {
            paquetes.getPackageInfo(paquete, PackageManager.GET_SERVICES or CON_DESACTIVADOS).services.orEmpty().toList()
        }
        val servicios = declarados.transformar { lista -> lista.mapNotNullTo(mutableSetOf()) { it.permission } }
        val receptores =
            permisosDeComponentes(paquete, PackageManager.GET_RECEIVERS) { it.receivers?.map { r -> r.permission } }
        val origen = origen(paquete)
        val firma = paquetes.firma(paquete)
        val leida = ObservacionApp(
            paquete = paquete,
            versionCodigo = info.dato(::version),
            certificados = paquetes.certificados(paquete, firma),
            certificadosAnteriores = certificadosAnteriores(firma),
            origen = origen,
            capacidades = capacidades(paquete, uid, pedidos, servicios, receptores),
            rasgos = rasgos(paquete, app, pedidos, servicios, origen),
            // Al final, porque es lo único que carga recursos de la otra app.
            detalle = detalles.leer(
                paquete, declarados, pedidos.contiene(permission.NFC), instaladas, conRecursos = etiquetas,
            ),
            etiqueta = if (etiquetas) {
                app.dato { recortarEtiqueta(paquetes.getApplicationLabel(it).toString()) }
            } else {
                Lectura.NoComprobable(Motivo.ERROR_LECTURA)
            },
            instalacion = Instalacion(
                info.leerDe { Instalacion.segundos(it.firstInstallTime) },
                info.leerDe { Instalacion.segundos(it.lastUpdateTime) },
                app.transformar { it.enabled },
            ),
            visible = if (iconos) visible(paquete) else null,
        )
        return Leida(leida, info.transformar(::sello))
    }

    /** Lo que ve la persona en el lanzador. El icono es de un desconocido: uno enorme puede cerrar el proceso. */
    @SuppressLint("QueryPermissionsNeeded")
    private fun visible(paquete: String): Visible {
        val inicio = Intent(Intent.ACTION_MAIN).addCategory(Intent.CATEGORY_LAUNCHER).setPackage(paquete)
        val actividad = leer { paquetes.queryIntentActivities(inicio, 0).firstOrNull() }
        return Visible(
            // De la actividad, como hace el lanzador. El filtro puede declarar otro nombre y otro icono que nadie ve.
            nombre = actividad.leerDe { leer { recortarEtiqueta(it.activityInfo.loadLabel(paquetes).toString()) } },
            icono = actividad.leerDe { info ->
                val propio = info.activityInfo.iconResource
                // Sin icono propio Android enseña uno genérico, que se parecería al de cualquier otra sin icono.
                if (propio == 0) Lectura.Ausente
                else leer { paquetes.getDrawable(paquete, propio, info.activityInfo.applicationInfo)?.let(::reducir) }
            },
        )
    }

    /** Sin la forma que le da el lanzador: cada fabricante usa una. */
    private fun reducir(icono: Drawable): String {
        val lado = Visible.LADO
        val mapa = Bitmap.createBitmap(lado, lado, Bitmap.Config.ARGB_8888)
        val lienzo = Canvas(mapa).apply { drawColor(Color.WHITE) }
        if (icono is AdaptiveIconDrawable) {
            // Sus capas miden una vez y media lo que se ve: lo de fuera queda para las animaciones.
            val margen = lado / 4
            for (capa in listOfNotNull(icono.background, icono.foreground)) {
                capa.setBounds(-margen, -margen, lado + margen, lado + margen)
                capa.draw(lienzo)
            }
        } else {
            icono.setBounds(0, 0, lado, lado)
            icono.draw(lienzo)
        }
        val colores = IntArray(lado * lado)
        mapa.getPixels(colores, 0, lado, 0, 0, lado, lado)
        mapa.recycle()
        return Visible.grises(colores)
    }

    /**
     * `false` si se desinstaló o no parece una app. Un fallo de lectura no la hace desaparecer.
     *
     * Android niega la ficha de las bibliotecas compartidas, que en su mayoría no hacen nada por sí mismas. Pero desde
     * Android 13 una app con servicios puede declararse biblioteca, así que se busca cualquier rastro de que lo sea.
     */
    fun esApp(paquete: String): Boolean = descrita(paquete) ||
        !desconocido { paquetes.getPackageUid(paquete, 0) } && tieneAccesos(paquete)

    /** Android da su ficha, o falló al darla. */
    fun descrita(paquete: String): Boolean = !desconocido { paquetes.getPackageInfo(paquete, 0) }

    private inline fun desconocido(consulta: () -> Unit): Boolean = try {
        consulta()
        false
    } catch (_: PackageManager.NameNotFoundException) {
        true
    } catch (_: RuntimeException) {
        false
    }

    /** Lo que no se puede comprobar cuenta como rastro. */
    @SuppressLint("QueryPermissionsNeeded")
    private fun tieneAccesos(paquete: String): Boolean {
        val listas = with(estado) {
            listOf(conIcono, accesibilidadAutorizada, accesibilidadEnMarcha, notificaciones, administradores)
        }
        if (listas.any { it is Lectura.Presente && paquete in it.valor }) return true
        fun buscar(accion: String) = Intent(accion).setPackage(paquete)
        val componentes = leerLectura {
            valor(
                SERVICIOS.any { paquetes.queryIntentServices(buscar(it), CON_DESACTIVADOS).isNotEmpty() } ||
                    RECEPTORES.any { paquetes.queryBroadcastReceivers(buscar(it), CON_DESACTIVADOS).isNotEmpty() } ||
                    paquetes.queryIntentActivities(buscar(Intent.ACTION_MAIN), CON_DESACTIVADOS).isNotEmpty(),
            )
        }
        val permisos = leerLectura {
            valor(tiene(paquete, permission.SEND_SMS) || PERMISOS.values.any { grupo -> grupo.any { tiene(paquete, it) } })
        }
        val sinAhorro = leerLectura { valor(energia.isIgnoringBatteryOptimizations(paquete)) }
        if (listOf(componentes, permisos, sinAhorro).any { it !is Lectura.Ausente }) return true
        // Hasta Android 10 no se pueden consultar, pero tampoco existe esta forma de ocultarse.
        val uid = leer { paquetes.getPackageUid(paquete, 0) }
        return Build.VERSION.SDK_INT >= Build.VERSION_CODES.R &&
            ACCESOS_ESPECIALES.values.any { accesoEspecial(uid, paquete, it) !is Lectura.Ausente }
    }

    private fun version(info: PackageInfo): Long? {
        @Suppress("DEPRECATION")
        val codigo =
            if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.P) info.longVersionCode else info.versionCode.toLong()
        return codigo.takeIf { it >= 0 }
    }

    /** Las apps que comparten usuario comparten los permisos: cuentan los que pide cualquiera de ellas. */
    @Suppress("DEPRECATION")
    private fun permisosPedidos(
        paquete: String,
        info: Lectura<PackageInfo>,
        uid: Lectura<Int>,
    ): Lectura<Set<String>> {
        if (info is Lectura.Presente && info.valor.sharedUserId == null) return leer { permisosPedidos(paquete) }
        return uid.leerDe { identificador ->
            pedidosPorUsuario.getOrPut(identificador) {
                leer { paquetes.getPackagesForUid(identificador)?.flatMapTo(mutableSetOf(), ::permisosPedidos) }
                    .dato { it }
            }
        }
    }

    private fun permisosPedidos(paquete: String): Set<String> =
        paquetes.getPackageInfo(paquete, PackageManager.GET_PERMISSIONS).requestedPermissions.orEmpty().toSet()

    private inline fun permisosDeComponentes(
        paquete: String,
        dato: Int,
        permisos: (PackageInfo) -> List<String?>?,
    ): Lectura<Set<String>> = leer {
        permisos(paquetes.getPackageInfo(paquete, dato or CON_DESACTIVADOS)).orEmpty().filterNotNull().toSet()
    }

    // --- Firma y origen ---

    /** Android solo deja cambiar de clave sin desinstalar si la anterior lo autorizó, y lo comprueba él. */
    private fun certificadosAnteriores(firma: Lectura<SigningInfo>): Lectura<Certificados> {
        // Antes de Android 9 no se podía cambiar.
        if (Build.VERSION.SDK_INT < Build.VERSION_CODES.P) return Lectura.Ausente
        return firma.leerDe { datos ->
            if (!datos.hasPastSigningCertificates()) return@leerDe Lectura.Ausente
            val vigentes = datos.apkContentsSigners.orEmpty().toSet()
            val anteriores = datos.signingCertificateHistory.orEmpty().filter { it !in vigentes }
            if (anteriores.isEmpty()) return@leerDe Lectura.Ausente
            Certificados.de(anteriores.map { it.toByteArray() })?.let { Lectura.Presente(it) }
                ?: Lectura.NoComprobable(Motivo.ERROR_LECTURA)
        }
    }

    private fun origen(paquete: String): Origen {
        if (Build.VERSION.SDK_INT < Build.VERSION_CODES.R) {
            @Suppress("DEPRECATION")
            val instalador = leer { paquetes.getInstallerPackageName(paquete) }
            return Origen.noComprobable(Motivo.VERSION_ANDROID).copy(instalador = soloValido(instalador))
        }
        val fuente = try {
            paquetes.getInstallSourceInfo(paquete)
        } catch (_: Exception) {
            return Origen.noComprobable(Motivo.ERROR_LECTURA)
        }
        // Android también lo calla si el iniciador se desinstaló o, hasta Android 13, si la app llegó por ADB.
        val iniciador = paqueteDeOrigen(
            fuente.initiatingPackageName, siFalta = Lectura.NoComprobable(Motivo.RESTRINGIDO_POR_SISTEMA),
        )
        return Origen(
            instalador = paqueteDeOrigen(fuente.installingPackageName, siFalta = Lectura.Ausente),
            iniciador = iniciador,
            certificadosIniciador = iniciador.dato { fuente.initiatingPackageSigningInfo?.let(::certificadosDe) },
            iniciadorDelSistema = iniciador.leerDe { valor(esDelSistema(paquetes.getApplicationInfo(it, 0))) },
        )
    }

    /** Sin permiso para ver todas las apps, Android responde «ninguno» también cuando oculta el nombre. */
    private fun paqueteDeOrigen(nombre: String?, siFalta: Lectura<Nothing>): Lectura<String> = when {
        nombre != null -> soloValido(Lectura.Presente(nombre))
        estado.veTodas -> siFalta
        else -> Lectura.NoComprobable(Motivo.PERMISO_FALTANTE)
    }

    private fun soloValido(nombre: Lectura<String>): Lectura<String> =
        if (nombre is Lectura.Presente && !esPaquete(nombre.valor)) {
            Lectura.NoComprobable(Motivo.ERROR_LECTURA)
        } else {
            nombre
        }

    private fun esDelSistema(app: ApplicationInfo) = app.flags and ApplicationInfo.FLAG_SYSTEM != 0

    // --- Accesos ---

    private fun capacidades(
        paquete: String,
        uid: Lectura<Int>,
        pedidos: Lectura<Set<String>>,
        servicios: Lectura<Set<String>>,
        receptores: Lectura<Set<String>>,
    ): Map<Capacidad, EstadoCapacidad> = Capacidad.entries.associateWith { capacidad ->
        when (capacidad) {
            Capacidad.ACCESIBILIDAD -> estadoPorLista(
                paquete,
                servicios.contiene(permission.BIND_ACCESSIBILITY_SERVICE),
                estado.accesibilidadAutorizada,
                estado.accesibilidadEnMarcha,
            )
            Capacidad.NOTIFICACIONES -> estadoPorLista(
                paquete,
                servicios.contiene(permission.BIND_NOTIFICATION_LISTENER_SERVICE),
                estado.notificaciones,
            )
            Capacidad.ADMINISTRADOR -> estadoPorLista(
                paquete,
                receptores.contiene(permission.BIND_DEVICE_ADMIN),
                estado.administradores,
            )
            Capacidad.VPN -> estadoSiPide(servicios.contiene(permission.BIND_VPN_SERVICE)) {
                Lectura.NoComprobable(Motivo.RESTRINGIDO_POR_SISTEMA)
            }
            Capacidad.SUPERPOSICION, Capacidad.INSTALAR_APPS, Capacidad.USO_DE_APPS -> {
                val acceso = ACCESOS_ESPECIALES.getValue(capacidad)
                estadoSiPide(pedidos.contiene(acceso.permiso)) { accesoEspecial(uid, paquete, acceso) }
            }
            Capacidad.SMS, Capacidad.UBICACION, Capacidad.MICROFONO, Capacidad.CAMARA, Capacidad.LLAMADAS,
            Capacidad.CONTACTOS,
            -> {
                val permisos = PERMISOS.getValue(capacidad)
                estadoSiPide(pedidos.leerDe { valor(permisos.any(it::contains)) }) {
                    leerLectura { valor(permisos.any { tiene(paquete, it) }) }
                }
            }
        }
    }

    /** Lo que no se pide no se puede tener. */
    private inline fun estadoSiPide(declarado: Valor, concedido: () -> Valor): EstadoCapacidad =
        estadoSinActividad(declarado, if (declarado is Lectura.Ausente) declarado else concedido())

    private fun tiene(paquete: String, permiso: String) =
        paquetes.checkPermission(permiso, paquete) == PackageManager.PERMISSION_GRANTED

    /** Hasta Android 10, consultar las operaciones de otra app exige un permiso reservado al sistema. */
    private fun accesoEspecial(uid: Lectura<Int>, paquete: String, acceso: AccesoEspecial): Valor {
        if (Build.VERSION.SDK_INT < Build.VERSION_CODES.R) return Lectura.NoComprobable(Motivo.VERSION_ANDROID)
        return uid.leerDe {
            @Suppress("DEPRECATION")
            when (operaciones.unsafeCheckOpNoThrow(acceso.operacion, it, paquete)) {
                AppOpsManager.MODE_ALLOWED, AppOpsManager.MODE_FOREGROUND -> valor(true)
                AppOpsManager.MODE_DEFAULT -> valor(tiene(paquete, acceso.permiso))
                else -> Lectura.Ausente
            }
        }
    }

    // --- Rasgos ---

    private fun rasgos(
        paquete: String,
        app: Lectura<ApplicationInfo>,
        pedidos: Lectura<Set<String>>,
        servicios: Lectura<Set<String>>,
        origen: Origen,
    ): Map<Rasgo, Valor> = Rasgo.entries.associateWith { rasgo ->
        when (rasgo) {
            Rasgo.SIN_ICONO_VISIBLE -> sinIcono(paquete)
            Rasgo.APP_DEL_SISTEMA -> app.leerDe { valor(esDelSistema(it)) }
            Rasgo.GESTIONADA_POR_MDM -> gestionadaPorMdm(estado.administradoras)
            Rasgo.EMULA_TARJETA_NFC -> servicios.contiene(permission.BIND_NFC_SERVICE)
            Rasgo.ARRANQUE_AUTOMATICO -> pedidos.contiene(permission.RECEIVE_BOOT_COMPLETED)
            Rasgo.EXENTA_DE_BATERIA -> leerLectura { valor(energia.isIgnoringBatteryOptimizations(paquete)) }
            Rasgo.SERVICIO_EN_PRIMER_PLANO -> {
                val declarado = pedidos.contiene(PERMISO_PRIMER_PLANO)
                // Las apps para versiones anteriores a Android 9 no necesitan declararlo.
                val obligado = app is Lectura.Presente && app.valor.targetSdkVersion >= Build.VERSION_CODES.P
                if (declarado is Lectura.Ausente && !obligado) Lectura.NoComprobable(Motivo.VERSION_ANDROID) else declarado
            }
            Rasgo.INICIADOR_DEL_SISTEMA -> origen.iniciadorDelSistema
        }
    }

    /** La lista global puede llegar cortada, así que la falta de icono se confirma preguntando por la app. */
    @SuppressLint("QueryPermissionsNeeded")
    private fun sinIcono(paquete: String): Valor {
        val apps = estado.conIcono
        if (apps is Lectura.Presente && paquete in apps.valor) return Lectura.Ausente
        val inicio = Intent(Intent.ACTION_MAIN).addCategory(Intent.CATEGORY_LAUNCHER).setPackage(paquete)
        return leerLectura { valor(paquetes.queryIntentActivities(inicio, 0).isEmpty()) }
    }

    private fun Lectura<Set<String>>.contiene(permiso: String): Valor = leerDe { valor(permiso in it) }

    private companion object {
        /** Existe desde Android 9. En versiones anteriores una app ya puede declararlo. */
        const val PERMISO_PRIMER_PLANO = "android.permission.FOREGROUND_SERVICE"

        val SERVICIOS = listOf(
            AccessibilityService.SERVICE_INTERFACE, NotificationListenerService.SERVICE_INTERFACE,
            VpnService.SERVICE_INTERFACE, InputMethod.SERVICE_INTERFACE, HostApduService.SERVICE_INTERFACE,
            OffHostApduService.SERVICE_INTERFACE,
        )
        val RECEPTORES = listOf(DeviceAdminReceiver.ACTION_DEVICE_ADMIN_ENABLED, Intent.ACTION_BOOT_COMPLETED)
    }
}
