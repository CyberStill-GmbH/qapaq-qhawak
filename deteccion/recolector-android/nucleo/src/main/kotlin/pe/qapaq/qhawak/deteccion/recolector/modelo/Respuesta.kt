package pe.qapaq.qhawak.deteccion.recolector.modelo

/** Pantalla de Android que puede abrir un paso. El nombre es el que usa el motor. */
public enum class AccionSistema(public val nombre: String) {
    LISTA_DE_ACCESIBILIDAD("lista_de_accesibilidad"),
    ADMINISTRADORES("administradores"),
    NOTIFICACIONES_DE_LA_APP("notificaciones_de_la_app"),
    LISTA_DE_NOTIFICACIONES("lista_de_notificaciones"),
    SUPERPOSICION_DE_LA_APP("superposicion_de_la_app"),
    LISTA_DE_SUPERPOSICION("lista_de_superposicion"),
    INSTALAR_DESDE_LA_APP("instalar_desde_la_app"),
    FICHA_DE_LA_APP("ficha_de_la_app"),
    DIALOGO_DE_DESINSTALAR("dialogo_de_desinstalar"),
    MODO_AVION("modo_avion"),
    CONEXIONES("conexiones"),
    DESARROLLADOR("desarrollador"),
    VPN("vpn"),
    SEGURIDAD("seguridad"),
    AJUSTES("ajustes"),
    INDICACIONES("indicaciones"),
}

/** Qué pasó al pedir una pantalla. Ninguna significa que el paso esté hecho. */
public enum class Apertura {
    ABIERTA,

    /** Este teléfono no la tiene. Toca la alternativa. */
    SIN_PANTALLA,

    /** Solo la atiende una app que no venía con el teléfono. Podría ser una falsa: no se abre. */
    NO_ES_DEL_SISTEMA,
}

/** Lo que Android dice de una app retirada, aparte de la lista de apps. No se guarda. */
public data class ObservacionRetirada(
    /** Sin código y con sus datos, desde Android 15. En duda si Android todavía la describe como instalada. */
    public val archivada: Valor,
    /** La accesibilidad, las notificaciones o la administración siguen a su nombre. */
    public val conAccesos: Valor,
    /** El teléfono o este perfil tiene quien lo administra, que puede ocultar apps. */
    public val conDueno: Valor,
    /** Hay otro perfil, que no se puede mirar. */
    public val otroPerfil: Valor,
)
