package pe.qapaq.qhawak.deteccion.recolector.android

import android.Manifest.permission
import android.app.AppOpsManager
import pe.qapaq.qhawak.deteccion.recolector.modelo.Capacidad

/** Permisos que se conceden desde un diálogo. Basta con uno. */
internal val PERMISOS: Map<Capacidad, Set<String>> = mapOf(
    Capacidad.SMS to setOf(
        permission.READ_SMS, permission.RECEIVE_SMS, permission.RECEIVE_MMS, permission.RECEIVE_WAP_PUSH,
    ),
    Capacidad.UBICACION to setOf(permission.ACCESS_FINE_LOCATION, permission.ACCESS_COARSE_LOCATION),
    Capacidad.MICROFONO to setOf(permission.RECORD_AUDIO),
    Capacidad.CAMARA to setOf(permission.CAMERA),
    Capacidad.LLAMADAS to setOf(permission.READ_CALL_LOG),
    Capacidad.CONTACTOS to setOf(permission.READ_CONTACTS),
)

/** Permiso que se concede en una pantalla propia de Ajustes, y la operación que guarda la respuesta. */
internal data class AccesoEspecial(val permiso: String, val operacion: String)

internal val ACCESOS_ESPECIALES: Map<Capacidad, AccesoEspecial> = mapOf(
    Capacidad.SUPERPOSICION to
        AccesoEspecial(permission.SYSTEM_ALERT_WINDOW, AppOpsManager.OPSTR_SYSTEM_ALERT_WINDOW),
    // La constante de esta operación no es pública. Si un fabricante la cambia, la lectura falla y consta así.
    Capacidad.INSTALAR_APPS to
        AccesoEspecial(permission.REQUEST_INSTALL_PACKAGES, "android:request_install_packages"),
    Capacidad.USO_DE_APPS to
        AccesoEspecial(permission.PACKAGE_USAGE_STATS, AppOpsManager.OPSTR_GET_USAGE_STATS),
)
