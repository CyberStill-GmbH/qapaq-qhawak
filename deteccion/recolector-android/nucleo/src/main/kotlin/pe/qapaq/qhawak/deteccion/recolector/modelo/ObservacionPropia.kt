package pe.qapaq.qhawak.deteccion.recolector.modelo

/**
 * Lo que Qhawak ve de sí misma, para que el motor decida sus avisos. No se guarda, no se registra y no sale del
 * teléfono: nombra apps de la persona.
 */
public class ObservacionPropia(
    public val paquete: String,
    public val certificados: Lectura<Certificados>,
    public val depurable: Valor,
    public val depurador: Valor,
    public val accesibilidadEnMarcha: Lectura<Set<String>>,
    public val accesibilidadAutorizada: Lectura<Set<String>>,
    public val ventanaTapada: Valor,
)
