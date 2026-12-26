package pe.qapaq.qhawak.deteccion.recolector.android

import android.Manifest.permission
import android.annotation.SuppressLint
import android.app.AppOpsManager
import android.content.pm.ApplicationInfo
import android.content.pm.PackageInfo
import android.content.pm.PackageManager
import android.content.pm.SigningInfo
import android.os.Build
import android.os.PowerManager
import android.annotation.TargetApi
import pe.qapaq.qhawak.deteccion.recolector.modelo.Capacidad
import pe.qapaq.qhawak.deteccion.recolector.modelo.Certificados
import pe.qapaq.qhawak.deteccion.recolector.modelo.EstadoCapacidad
import pe.qapaq.qhawak.deteccion.recolector.modelo.Lectura
import pe.qapaq.qhawak.deteccion.recolector.modelo.Motivo
import pe.qapaq.qhawak.deteccion.recolector.modelo.ObservacionApp
import pe.qapaq.qhawak.deteccion.recolector.modelo.Origen
import pe.qapaq.qhawak.deteccion.recolector.modelo.Rasgo
import pe.qapaq.qhawak.deteccion.recolector.modelo.Valor
import pe.qapaq.qhawak.deteccion.recolector.modelo.esPaquete
import pe.qapaq.qhawak.deteccion.recolector.modelo.estadoAccesibilidad
import pe.qapaq.qhawak.deteccion.recolector.modelo.estadoPorLista
import pe.qapaq.qhawak.deteccion.recolector.modelo.estadoSinActividad
import pe.qapaq.qhawak.deteccion.recolector.modelo.gestionadaPorMdm
import pe.qapaq.qhawak.deteccion.recolector.modelo.recortarEtiqueta
import pe.qapaq.qhawak.deteccion.recolector.modelo.valor

/** Lee una app cada vez. */
internal class LectorDeApp(
    private val paquetes: PackageManager,
    private val operaciones: AppOpsManager,
    private val energia: PowerManager,
    private val estado: EstadoGlobal,
) {
    fun leer(paquete: String): ObservacionApp? {
        val info = try {
            paquetes.getPackageInfo(paquete, PackageManager.GET_PERMISSIONS)
        } catch (_: PackageManager.NameNotFoundException) {
            return null
        } catch (_: RuntimeException) {
            return ObservacionApp.noComprobable(paquete, Motivo.ERROR_LECTURA)
        }
        val app = info.applicationInfo ?: return ObservacionApp.noComprobable(paquete, Motivo.ERROR_LECTURA)
        // En consultas separadas: si una app declara tanto que una no cabe en la respuesta, quedan las demás.
        val servicios = permisosDeComponentes(paquete, PackageManager.GET_SERVICES) { it.services?.map { s -> s.permission } }
        val receptores = permisosDeComponentes(paquete, PackageManager.GET_RECEIVERS) { it.receivers?.map { r -> r.permission } }
        val origen = origen(paquete)
        return ObservacionApp(
            paquete = paquete,
            versionCodigo = version(info),
            etiqueta = leer { recortarEtiqueta(paquetes.getApplicationLabel(app).toString()) },
            certificados = certificados(paquete),
            origen = origen,
            capacidades = capacidades(info, app, servicios, receptores),
            rasgos = rasgos(info, app, servicios, origen),
        )
    }

    private fun version(info: PackageInfo): Lectura<Long> {
        @Suppress("DEPRECATION")
        val codigo =
            if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.P) info.longVersionCode else info.versionCode.toLong()
        return if (codigo >= 0) Lectura.Presente(codigo) else Lectura.NoComprobable(Motivo.ERROR_LECTURA)
    }

    private inline fun permisosDeComponentes(
        paquete: String,
        dato: Int,
        permisos: (PackageInfo) -> List<String?>?,
    ): Lectura<Set<String>> = leer {
        permisos(paquetes.getPackageInfo(paquete, dato or CON_DESACTIVADOS)).orEmpty().filterNotNull().toSet()
    }

    // --- Firma y origen ---

    @SuppressLint("PackageManagerGetSignatures")
    @Suppress("DEPRECATION")
    private fun certificados(paquete: String): Lectura<Certificados> {
        val lectura = leer {
            if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.P) {
                paquetes.getPackageInfo(paquete, PackageManager.GET_SIGNING_CERTIFICATES).signingInfo
                    ?.let(::certificados)
            } else {
                paquetes.getPackageInfo(paquete, PackageManager.GET_SIGNATURES).signatures
                    ?.let { firmas -> Certificados.de(firmas.map { it.toByteArray() }) }
            }
        }
        // Toda app instalada está firmada.
        return if (lectura is Lectura.Ausente) Lectura.NoComprobable(Motivo.ERROR_LECTURA) else lectura
    }

    @TargetApi(Build.VERSION_CODES.P)
    private fun certificados(firma: SigningInfo): Certificados? =
        firma.apkContentsSigners?.let { firmas -> Certificados.de(firmas.map { it.toByteArray() }) }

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
        val iniciador = paqueteDeOrigen(fuente.initiatingPackageName)
        return Origen(
            instalador = paqueteDeOrigen(fuente.installingPackageName),
            iniciador = iniciador,
            certificadosIniciador = when (iniciador) {
                is Lectura.Presente -> fuente.initiatingPackageSigningInfo?.let(::certificados)
                    ?.let { Lectura.Presente(it) } ?: Lectura.NoComprobable(Motivo.ERROR_LECTURA)
                Lectura.Ausente -> Lectura.Ausente
                is Lectura.NoComprobable -> iniciador
            },
            iniciadorDelSistema = when (iniciador) {
                is Lectura.Presente ->
                    leerLectura { valor(esDelSistema(paquetes.getApplicationInfo(iniciador.valor, 0))) }
                Lectura.Ausente -> Lectura.Ausente
                is Lectura.NoComprobable -> iniciador
            },
        )
    }

    /** Sin permiso para ver todas las apps, Android responde «ninguno» también cuando oculta el nombre. */
    private fun paqueteDeOrigen(nombre: String?): Lectura<String> = when {
        nombre != null -> soloValido(Lectura.Presente(nombre))
        estado.veTodas -> Lectura.Ausente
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
        info: PackageInfo,
        app: ApplicationInfo,
        servicios: Lectura<Set<String>>,
        receptores: Lectura<Set<String>>,
    ): Map<Capacidad, EstadoCapacidad> {
        val paquete = info.packageName
        val pedidos = info.requestedPermissions.orEmpty().toSet()
        // Las apps que comparten usuario comparten también los permisos, aunque no los pidan.
        @Suppress("DEPRECATION")
        val comparteUsuario = info.sharedUserId != null
        fun tiene(permiso: String) =
            paquetes.checkPermission(permiso, paquete) == PackageManager.PERMISSION_GRANTED

        return Capacidad.entries.associateWith { capacidad ->
            when (capacidad) {
                Capacidad.ACCESIBILIDAD -> estadoAccesibilidad(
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
                Capacidad.VPN -> {
                    val declarado = servicios.contiene(permission.BIND_VPN_SERVICE)
                    val concedido =
                        if (declarado is Lectura.Ausente) declarado
                        else Lectura.NoComprobable(Motivo.RESTRINGIDO_POR_SISTEMA)
                    estadoSinActividad(declarado, concedido)
                }
                Capacidad.SUPERPOSICION, Capacidad.INSTALAR_APPS, Capacidad.USO_DE_APPS -> {
                    val acceso = ACCESOS_ESPECIALES.getValue(capacidad)
                    val declarado = valor(acceso.permiso in pedidos)
                    val concedido =
                        if (declarado is Lectura.Ausente && !comparteUsuario) declarado
                        else accesoEspecial(app.uid, paquete, acceso)
                    estadoSinActividad(declarado, concedido)
                }
                Capacidad.SMS, Capacidad.UBICACION, Capacidad.MICROFONO, Capacidad.CAMARA, Capacidad.LLAMADAS,
                Capacidad.CONTACTOS,
                -> {
                    val permisos = PERMISOS.getValue(capacidad)
                    val declarado = valor(permisos.any { it in pedidos })
                    val concedido =
                        if (declarado is Lectura.Ausente && !comparteUsuario) declarado
                        else leerLectura { valor(permisos.any(::tiene)) }
                    estadoSinActividad(declarado, concedido)
                }
            }
        }
    }

    /** Hasta Android 10, consultar las operaciones de otra app exige un permiso reservado al sistema. */
    private fun accesoEspecial(uid: Int, paquete: String, acceso: AccesoEspecial): Valor {
        if (Build.VERSION.SDK_INT < Build.VERSION_CODES.R) return Lectura.NoComprobable(Motivo.VERSION_ANDROID)
        return leerLectura {
            @Suppress("DEPRECATION")
            when (operaciones.unsafeCheckOpNoThrow(acceso.operacion, uid, paquete)) {
                AppOpsManager.MODE_ALLOWED, AppOpsManager.MODE_FOREGROUND -> valor(true)
                AppOpsManager.MODE_DEFAULT ->
                    valor(paquetes.checkPermission(acceso.permiso, paquete) == PackageManager.PERMISSION_GRANTED)
                else -> Lectura.Ausente
            }
        }
    }

    // --- Rasgos ---

    private fun rasgos(
        info: PackageInfo,
        app: ApplicationInfo,
        servicios: Lectura<Set<String>>,
        origen: Origen,
    ): Map<Rasgo, Valor> {
        val paquete = info.packageName
        val pedidos = info.requestedPermissions.orEmpty().toSet()
        return Rasgo.entries.associateWith { rasgo ->
            when (rasgo) {
                Rasgo.SIN_ICONO_VISIBLE -> when (val apps = estado.conIcono) {
                    is Lectura.Presente -> valor(paquete !in apps.valor)
                    Lectura.Ausente -> Lectura.NoComprobable(Motivo.ERROR_LECTURA)
                    is Lectura.NoComprobable -> apps
                }
                Rasgo.APP_DEL_SISTEMA -> valor(esDelSistema(app))
                Rasgo.GESTIONADA_POR_MDM -> gestionadaPorMdm(paquete, estado.administradoras, origen.iniciador)
                Rasgo.EMULA_TARJETA_NFC -> servicios.contiene(permission.BIND_NFC_SERVICE)
                Rasgo.ARRANQUE_AUTOMATICO -> valor(permission.RECEIVE_BOOT_COMPLETED in pedidos)
                Rasgo.EXENTA_DE_BATERIA -> leerLectura { valor(energia.isIgnoringBatteryOptimizations(paquete)) }
                Rasgo.SERVICIO_EN_PRIMER_PLANO -> when {
                    PERMISO_PRIMER_PLANO in pedidos -> valor(true)
                    // Las apps para versiones anteriores a Android 9 no necesitan declararlo.
                    app.targetSdkVersion < Build.VERSION_CODES.P -> Lectura.NoComprobable(Motivo.VERSION_ANDROID)
                    else -> Lectura.Ausente
                }
                Rasgo.INICIADOR_DEL_SISTEMA -> origen.iniciadorDelSistema
            }
        }
    }

    private fun Lectura<Set<String>>.contiene(permiso: String): Valor = when (this) {
        is Lectura.Presente -> valor(permiso in this.valor)
        Lectura.Ausente -> Lectura.Ausente
        is Lectura.NoComprobable -> this
    }

    private companion object {
        /** Existe desde Android 9. En versiones anteriores una app ya puede declararlo. */
        const val PERMISO_PRIMER_PLANO = "android.permission.FOREGROUND_SERVICE"
    }
}
