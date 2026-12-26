package pe.qapaq.qhawak.deteccion.recolector.modelo

/** Paquetes de una lista de componentes de Ajustes, separados por dos puntos. Sin valor, no hay ninguno. */
public fun paquetesDeAjuste(texto: String?): Set<String> =
    texto.orEmpty().split(':').map { it.substringBefore('/').trim() }.filter(::esPaquete).toSet()

/**
 * Estado de un acceso que Android guarda en una lista de apps autorizadas: accesibilidad, lectura de notificaciones y
 * administración.
 *
 * Autorizar y activar es lo mismo, porque Android enlaza el servicio o da de alta al administrador en cuanto se
 * autoriza. [enMarcha] añade los que Android dice tener enlazados. Que falte uno en ella no prueba nada: Android 8 a 13
 * omite los servicios de accesibilidad que no declaran su tipo de respuesta, y una app podría esconderse así.
 */
public fun estadoPorLista(
    paquete: String,
    declarado: Valor,
    autorizados: Lectura<Set<String>>,
    enMarcha: Lectura<Set<String>> = Lectura.Ausente,
): EstadoCapacidad {
    val vista = enMarcha is Lectura.Presente && paquete in enMarcha.valor
    val concedido = if (vista) valor(true) else pertenencia(paquete, autorizados)
    return EstadoCapacidad(
        declarado = if (concedido is Lectura.Presente) valor(true) else declarado,
        concedido = concedido,
        activo = concedido,
    )
}

/**
 * Ninguna app corriente puede saber si otra usa el acceso en este momento. Sin concesión, no puede usarlo. Lo concedido
 * tuvo que declararse, aunque no se pudiera leer.
 */
public fun estadoSinActividad(declarado: Valor, concedido: Valor): EstadoCapacidad = EstadoCapacidad(
    declarado = if (concedido is Lectura.Presente) valor(true) else declarado,
    concedido = concedido,
    activo = when (concedido) {
        is Lectura.Presente -> Lectura.NoComprobable(Motivo.RESTRINGIDO_POR_SISTEMA)
        Lectura.Ausente -> Lectura.Ausente
        is Lectura.NoComprobable -> concedido
    },
)

private fun pertenencia(paquete: String, lista: Lectura<Set<String>>): Valor = when (lista) {
    is Lectura.Presente -> valor(paquete in lista.valor)
    Lectura.Ausente -> Lectura.Ausente
    is Lectura.NoComprobable -> lista
}

/**
 * Si la administración corporativa instaló la app. Esta señal descarta reglas.
 *
 * Con un dueño del dispositivo o del perfil nunca responde que sí. Cualquiera con el teléfono en la mano puede nombrar
 * dueña a una app espía por ADB, y Android no dice si la administración es de una empresa. [administradoras] son esas
 * dueñas.
 */
public fun gestionadaPorMdm(administradoras: Lectura<Set<String>>): Valor = when (administradoras) {
    is Lectura.Presente ->
        if (administradoras.valor.isEmpty()) Lectura.Ausente
        else Lectura.NoComprobable(Motivo.RESTRINGIDO_POR_SISTEMA)
    Lectura.Ausente -> Lectura.Ausente
    is Lectura.NoComprobable -> administradoras
}
