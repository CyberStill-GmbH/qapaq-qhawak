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

/** Ninguna app corriente puede saber si otra usa el acceso en este momento. Sin concesión, no puede usarlo. */
public fun estadoSinActividad(declarado: Valor, concedido: Valor): EstadoCapacidad = EstadoCapacidad(
    declarado = declarado,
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
 * Si la administración corporativa instaló la app. Descarta reglas, así que solo es cierto cuando el sistema lo prueba.
 *
 * [administradoras] son las apps dueñas del dispositivo o del perfil.
 */
public fun gestionadaPorMdm(paquete: String, administradoras: Lectura<Set<String>>, iniciador: Lectura<String>): Valor {
    val duenas = when (administradoras) {
        is Lectura.Presente -> administradoras.valor
        Lectura.Ausente -> emptySet()
        is Lectura.NoComprobable -> return administradoras
    }
    return when {
        duenas.isEmpty() -> Lectura.Ausente
        paquete in duenas -> valor(true)
        iniciador is Lectura.Presente && iniciador.valor in duenas -> valor(true)
        iniciador is Lectura.NoComprobable -> iniciador
        // La administración también puede instalar a través de Google Play, y eso no se distingue.
        else -> Lectura.NoComprobable(Motivo.RESTRINGIDO_POR_SISTEMA)
    }
}
