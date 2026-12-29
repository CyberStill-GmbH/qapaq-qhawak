package pe.qapaq.qhawak.deteccion.recolector.contrato

import pe.qapaq.qhawak.deteccion.recolector.modelo.ConfiguracionServicio
import pe.qapaq.qhawak.deteccion.recolector.modelo.DetalleAccesibilidad
import pe.qapaq.qhawak.deteccion.recolector.modelo.DetalleNfc
import pe.qapaq.qhawak.deteccion.recolector.modelo.Lectura
import pe.qapaq.qhawak.deteccion.recolector.modelo.Objetivo
import pe.qapaq.qhawak.deteccion.recolector.modelo.ObservacionApp
import pe.qapaq.qhawak.deteccion.recolector.modelo.ObservacionDispositivo
import pe.qapaq.qhawak.deteccion.recolector.modelo.Valor
import pe.qapaq.qhawak.deteccion.recolector.modelo.recortado
import pe.qapaq.qhawak.deteccion.recolector.modelo.transformar

/** Versión del contrato que entiende el motor. */
private const val CONTRATO = 1L

/**
 * Lo que puede ocupar el detalle de accesibilidad. El motor rechaza una observación de más de 64 KiB, y sin este detalle
 * ninguna pasa de 20.
 */
private const val DETALLE_MAXIMO = 32 * 1024

/** Documento `observacion_app` del contrato v1, en una sola línea. */
public fun escribirObservacionApp(app: ObservacionApp): String = documento("observacion_app") {
    campo("paquete", app.paquete)
    lectura("version_codigo", app.versionCodigo) { numero(it) }
    lectura("etiqueta", app.etiqueta) { texto(it) }
    lectura("instalador", app.origen.instalador) { texto(it) }
    lectura("iniciador", app.origen.iniciador) { texto(it) }
    lectura("iniciador_certificados_sha256", app.origen.certificadosIniciador.transformar { it.sha256 }, ::huellas)
    lectura("certificados_sha256", app.certificados.transformar { it.sha256 }, ::huellas)
    lectura("certificados_anteriores_sha256", app.certificadosAnteriores.transformar { it.sha256 }, ::huellas)
    lectura("certificados_sha1", app.certificados.transformar { it.sha1 }, ::huellas)
    lectura("instalada", app.instalacion.instalada) { numero(it) }
    lectura("actualizada", app.instalacion.actualizada) { numero(it) }
    lectura("habilitada", app.instalacion.habilitada) { booleano(it) }
    campo("senales") {
        lista {
            for ((capacidad, estado) in app.capacidades) {
                senal("${capacidad.codigo}.declarado", estado.declarado)
                senal("${capacidad.codigo}.concedido", estado.concedido)
                senal("${capacidad.codigo}.activo", estado.activo)
            }
            for ((rasgo, estado) in app.rasgos) senal("app.${rasgo.codigo}", estado)
        }
    }
    val accesibilidad = app.detalle.accesibilidad.transformar { detalle ->
        detalle.recortado { EscritorJson().apply { servicios(it) }.toString().length <= DETALLE_MAXIMO }
    }
    lectura("accesibilidad_servicios", accesibilidad) { servicios(it) }
    campo("nfc_detalle") { nfc(app.detalle.nfc) }
    app.visible?.let { visible ->
        lectura("nombre_en_lanzador", visible.nombre) { texto(it) }
        lectura("icono", visible.icono) { texto(it) }
    }
}

private fun EscritorJson.servicios(detalle: DetalleAccesibilidad) = objeto {
    campo("servicios") {
        lista {
            for (servicio in detalle.servicios) {
                objeto {
                    valor("autorizado", servicio.autorizado)
                    lectura("manifiesto", servicio.manifiesto) { configuracion(it) }
                    lectura("enlazada", servicio.enlazada) { configuracion(it) }
                }
            }
        }
    }
    campo("omitidos", detalle.omitidos.toLong())
}

private fun EscritorJson.configuracion(configuracion: ConfiguracionServicio) = objeto {
    campo("capacidades") { lista { configuracion.capacidades.sorted().forEach { texto(it.codigo) } } }
    campo("eventos") { lista { configuracion.eventos.sorted().forEach { texto(it.codigo) } } }
    lectura("objetivo", configuracion.objetivo) { objetivo ->
        objeto {
            when (objetivo) {
                Objetivo.Todas -> campo("tipo", "todas")
                is Objetivo.Concretas -> {
                    campo("tipo", "concretas")
                    campo("total", objetivo.total.toLong())
                    lectura("instaladas", objetivo.instaladas) { numero(it.toLong()) }
                    lectura("paquetes", objetivo.paquetes) { nombres -> lista { nombres.sorted().forEach { texto(it) } } }
                }
            }
        }
    }
    valor("herramienta", configuracion.herramienta)
}

private fun EscritorJson.nfc(detalle: DetalleNfc) = objeto {
    valor("permiso", detalle.permiso)
    lectura("categorias", detalle.categorias) { categorias -> lista { categorias.sorted().forEach { texto(it.codigo) } } }
    valor("elegida_para_pagar", detalle.elegidaParaPagar)
}

/** Documento `observacion_dispositivo` del contrato v1, en una sola línea. */
public fun escribirObservacionDispositivo(dispositivo: ObservacionDispositivo): String =
    documento("observacion_dispositivo") {
        campo("nivel_api", dispositivo.nivelApi.toLong())
        lectura("parche_seguridad", dispositivo.parcheSeguridad) { texto(it) }
        campo("senales") {
            lista {
                for ((senal, estado) in dispositivo.senales) senal("dispositivo.${senal.codigo}", estado)
            }
        }
    }

private fun documento(tipo: String, contenido: EscritorJson.() -> Unit): String = EscritorJson().apply {
    objeto {
        campo("contrato", CONTRATO)
        campo("tipo", tipo)
        contenido()
    }
}.toString()

private fun huellas(json: EscritorJson, valores: List<String>) = json.lista { valores.forEach { texto(it) } }

private fun <T> EscritorJson.lectura(nombre: String, lectura: Lectura<T>, valor: EscritorJson.(T) -> Unit) =
    campo(nombre) {
        objeto {
            estado(lectura)
            if (lectura is Lectura.Presente) campo("valor") { valor(lectura.valor) }
        }
    }

private fun EscritorJson.valor(nombre: String, valor: Valor) = campo(nombre) { objeto { estado(valor) } }

private fun EscritorJson.senal(nombre: String, valor: Valor) = objeto {
    campo("senal", nombre)
    estado(valor)
}

private fun EscritorJson.estado(lectura: Lectura<*>) = when (lectura) {
    is Lectura.Presente -> campo("estado", "presente")
    Lectura.Ausente -> campo("estado", "ausente")
    is Lectura.NoComprobable -> {
        campo("estado", "no_comprobable")
        campo("motivo", lectura.motivo.codigo)
    }
}
