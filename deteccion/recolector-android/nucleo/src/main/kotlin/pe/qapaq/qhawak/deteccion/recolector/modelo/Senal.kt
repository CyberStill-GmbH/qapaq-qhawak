package pe.qapaq.qhawak.deteccion.recolector.modelo

/** Acceso sensible de una app. */
public enum class Capacidad(public val codigo: String) {
    ACCESIBILIDAD("accesibilidad"),
    SUPERPOSICION("superposicion"),
    NOTIFICACIONES("notificaciones"),
    SMS("sms"),
    ADMINISTRADOR("administrador"),
    UBICACION("ubicacion"),
    MICROFONO("microfono"),
    CAMARA("camara"),
    LLAMADAS("llamadas"),
    CONTACTOS("contactos"),
    INSTALAR_APPS("instalar_apps"),
    USO_DE_APPS("uso_de_apps"),
    VPN("vpn"),
}

/** Lo que se sabe de un acceso. Pedirlo, tenerlo y usarlo son cosas distintas. */
public data class EstadoCapacidad(
    /** Lo pide en su manifiesto. */
    val declarado: Valor,
    /** Lo tiene autorizado. */
    val concedido: Valor,
    /** Lo tiene en funcionamiento. */
    val activo: Valor,
)

/** Característica de una app. El motor calcula las demás. */
public enum class Rasgo(public val codigo: String) {
    SIN_ICONO_VISIBLE("sin_icono_visible"),
    APP_DEL_SISTEMA("app_del_sistema"),
    GESTIONADA_POR_MDM("gestionada_por_mdm"),
    EMULA_TARJETA_NFC("emula_tarjeta_nfc"),
    ARRANQUE_AUTOMATICO("arranque_automatico"),
    EXENTA_DE_BATERIA("exenta_de_bateria"),
    SERVICIO_EN_PRIMER_PLANO("servicio_en_primer_plano"),
    INICIADOR_DEL_SISTEMA("iniciador_del_sistema"),
}

/** Estado del teléfono. */
public enum class SenalDispositivo(public val codigo: String) {
    DEPURACION_USB("depuracion_usb"),
    DEPURACION_INALAMBRICA("depuracion_inalambrica"),
    OPCIONES_DESARROLLADOR("opciones_desarrollador"),
    SIN_BLOQUEO_PANTALLA("sin_bloqueo_pantalla"),
    VPN_EN_RED_ACTIVA("vpn_en_red_activa"),
    INDICIOS_ROOT("indicios_root"),
    CERTIFICADOS_ANADIDOS("certificados_anadidos"),
    CON_ADMINISTRACION("con_administracion"),
}
