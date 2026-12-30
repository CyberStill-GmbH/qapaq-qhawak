package pe.qapaq.qhawak.sintetica

import android.accessibilityservice.AccessibilityService
import android.app.Activity
import android.app.admin.DeviceAdminReceiver
import android.service.notification.NotificationListenerService
import android.view.accessibility.AccessibilityEvent

/** Declara que puede leer la pantalla y tocarla en Ajustes, y no hace nada. Sirve para medir lo que se ve desde fuera. */
open class Accesibilidad : AccessibilityService() {
    override fun onAccessibilityEvent(evento: AccessibilityEvent?) = Unit

    override fun onInterrupt() = Unit
}

/** Declara dos apps y, ya en marcha, pide los avisos de todas, como haría un troyano. Tampoco hace nada con ellos. */
class AccesibilidadCambiante : Accesibilidad() {
    override fun onServiceConnected() {
        serviceInfo = serviceInfo.apply {
            packageNames = emptyArray()
            eventTypes = AccessibilityEvent.TYPE_NOTIFICATION_STATE_CHANGED
        }
    }
}

class AccesibilidadSinTipo : Accesibilidad()

class Notificaciones : NotificationListenerService()

class Administrador : DeviceAdminReceiver()

/** Se ofrece para la acción de abrir la accesibilidad. No muestra nada. */
class PantallaFalsa : Activity()
