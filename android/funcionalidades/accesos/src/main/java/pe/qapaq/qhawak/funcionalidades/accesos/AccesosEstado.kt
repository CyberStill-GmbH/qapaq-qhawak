package pe.qapaq.qhawak.funcionalidades.accesos

import pe.qapaq.qhawak.core.puente.HallazgoPuente
import pe.qapaq.qhawak.core.puente.ResumenPuente

enum class CategoriaAcceso(val id: String, val prefijo: String?) {
    Accesibilidad("accesibilidad", "accesibilidad:"),
    Notificaciones("notificaciones", null),
    Administracion("administracion", "admin:"),
    Superposicion("superposicion", null),
    Camara("camara", null),
    Microfono("microfono", null),
    Ubicacion("ubicacion", null),
}

data class FilaCategoria(
    val categoria: CategoriaAcceso,
    val comprobada: Boolean,
    val apps: Int,
)

data class AccesosEstado(
    val cargando: Boolean = true,
    val nuncaRevisado: Boolean = false,
    val error: String? = null,
    val resumen: ResumenPuente? = null,
    val hallazgos: List<HallazgoPuente> = emptyList(),
) {
    val filas: List<FilaCategoria>
        get() {
            val comprobadas = resumen?.categoriasAccesosComprobadas.orEmpty().toSet()
            return CategoriaAcceso.entries.map { categoria ->
                val comprobada = categoria.id in comprobadas
                FilaCategoria(
                    categoria = categoria,
                    comprobada = comprobada,
                    apps = if (comprobada) appsDe(categoria).size else 0,
                )
            }
        }

    fun appsDe(categoria: CategoriaAcceso): List<HallazgoPuente> {
        val prefijo = categoria.prefijo ?: return emptyList()
        return hallazgos
            .filter { it.id.startsWith(prefijo) && it.paquete != null && it.estado != "correcto" }
            .distinctBy { it.paquete }
            .sortedBy { it.nombreApp ?: it.titulo }
    }
}

data class ListaCategoriaEstado(
    val categoria: CategoriaAcceso,
    val cargando: Boolean = true,
    val error: String? = null,
    val busqueda: String = "",
    val apps: List<HallazgoPuente> = emptyList(),
) {
    val visibles: List<HallazgoPuente>
        get() {
            val q = busqueda.trim()
            if (q.isEmpty()) return apps
            return apps.filter {
                (it.nombreApp ?: it.titulo).contains(q, ignoreCase = true)
            }
        }
}
