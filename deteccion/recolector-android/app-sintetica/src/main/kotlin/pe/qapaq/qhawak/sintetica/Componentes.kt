package pe.qapaq.qhawak.sintetica

import android.accessibilityservice.AccessibilityService
import android.app.admin.DeviceAdminReceiver
import android.service.notification.NotificationListenerService
import android.view.accessibility.AccessibilityEvent

/** No pide eventos ni permiso para leer la pantalla. */
open class Accesibilidad : AccessibilityService() {
    override fun onAccessibilityEvent(evento: AccessibilityEvent?) = Unit

    override fun onInterrupt() = Unit
}

class AccesibilidadSinTipo : Accesibilidad()

class Notificaciones : NotificationListenerService()

class Administrador : DeviceAdminReceiver()
