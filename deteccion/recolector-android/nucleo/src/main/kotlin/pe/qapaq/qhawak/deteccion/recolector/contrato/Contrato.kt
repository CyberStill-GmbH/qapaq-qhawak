package pe.qapaq.qhawak.deteccion.recolector.contrato

import pe.qapaq.qhawak.deteccion.recolector.modelo.Lectura
import pe.qapaq.qhawak.deteccion.recolector.modelo.ObservacionApp
import pe.qapaq.qhawak.deteccion.recolector.modelo.ObservacionDispositivo
import pe.qapaq.qhawak.deteccion.recolector.modelo.Valor
import pe.qapaq.qhawak.deteccion.recolector.modelo.transformar

/** Versión del contrato que entiende el motor. */
private const val CONTRATO = 1L

/** Documento `observacion_app` del contrato v1, en una sola línea. */
public fun escribirObservacionApp(app: ObservacionApp): String = documento("observacion_app") {
    campo("paquete", app.paquete)
    lectura("version_codigo", app.versionCodigo) { numero(it) }
    lectura("etiqueta", app.etiqueta) { texto(it) }
    lectura("instalador", app.origen.instalador) { texto(it) }
    lectura("iniciador", app.origen.iniciador) { texto(it) }
    lectura("iniciador_certificados_sha256", app.origen.certificadosIniciador.transformar { it.sha256 }, ::huellas)
    lectura("certificados_sha256", app.certificados.transformar { it.sha256 }, ::huellas)
    lectura("certificados_sha1", app.certificados.transformar { it.sha1 }, ::huellas)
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
