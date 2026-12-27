package pe.qapaq.qhawak.adaptadores.almacenamiento

import android.content.Context
import androidx.datastore.preferences.core.booleanPreferencesKey
import androidx.datastore.preferences.core.edit
import androidx.datastore.preferences.preferencesDataStore
import kotlinx.coroutines.flow.first
import kotlinx.coroutines.flow.map

private val Context.preferencias by preferencesDataStore("preferencias_qhawak")

class PreferenciasLocales(private val contexto: Context) {
    suspend fun bienvenidaVista(): Boolean =
        contexto.preferencias.data.map { it[BIENVENIDA] ?: false }.first()

    suspend fun marcarBienvenidaVista() {
        contexto.preferencias.edit { it[BIENVENIDA] = true }
    }

    suspend fun vigilanciaActiva(): Boolean =
        contexto.preferencias.data.map { it[VIGILANCIA] ?: false }.first()

    suspend fun marcarVigilancia(activa: Boolean) {
        contexto.preferencias.edit { it[VIGILANCIA] = activa }
    }

    companion object {
        private val BIENVENIDA = booleanPreferencesKey("bienvenida_vista")
        private val VIGILANCIA = booleanPreferencesKey("vigilancia_continua")
    }
}
