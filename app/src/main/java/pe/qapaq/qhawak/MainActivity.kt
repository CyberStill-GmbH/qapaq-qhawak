package pe.qapaq.qhawak

import android.app.Activity
import android.app.AlertDialog
import android.content.ActivityNotFoundException
import android.content.ComponentName
import android.content.Intent
import android.content.pm.PackageManager
import android.graphics.Color
import android.graphics.Typeface
import android.graphics.drawable.GradientDrawable
import android.net.Uri
import android.os.Build
import android.os.Bundle
import android.provider.Settings
import android.view.Gravity
import android.view.View
import android.view.ViewGroup
import android.widget.*
import java.text.DateFormat
import java.util.Date
import java.util.concurrent.CancellationException
import java.util.concurrent.Executors
import java.util.concurrent.Future
import kotlin.math.roundToInt

class MainActivity : Activity() {
    private val fondo = Color.rgb(246, 248, 244)
    private val tinta = Color.rgb(23, 46, 41)
    private val verde = Color.rgb(18, 75, 67)
    private val secundario = Color.rgb(68, 90, 83)
    private val ejecutor = Executors.newSingleThreadExecutor()
    private var consulta: Future<*>? = null
    private var generacion = 0L
    private lateinit var estadoRevision: TextView
    private lateinit var botonRevisar: Button
    private lateinit var progreso: ProgressBar
    private lateinit var lista: ListView
    private val resultados = Resultados()
    private lateinit var alcanceRevision: TextView
    private var vistaPrevia: AlertDialog? = null

    override fun onCreate(savedInstanceState: Bundle?) {
        setTheme(android.R.style.Theme_Material_Light_NoActionBar)
        super.onCreate(savedInstanceState)
        val raiz = LinearLayout(this).apply {
            orientation = LinearLayout.VERTICAL
            setBackgroundColor(fondo)
            fitsSystemWindows = true
        }
        @Suppress("DEPRECATION")
        window.decorView.systemUiVisibility = View.SYSTEM_UI_FLAG_LIGHT_STATUS_BAR or
            View.SYSTEM_UI_FLAG_LIGHT_NAVIGATION_BAR
        @Suppress("DEPRECATION")
        window.statusBarColor = fondo
        @Suppress("DEPRECATION")
        window.navigationBarColor = fondo

        val marca = LinearLayout(this).apply {
            gravity = Gravity.CENTER_VERTICAL
            setPadding(dp(20), dp(8), dp(20), dp(8))
        }
        marca.addView(ImageView(this).apply {
            setImageResource(R.drawable.ic_qhawak)
            importantForAccessibility = View.IMPORTANT_FOR_ACCESSIBILITY_NO
        }, dp(32), dp(32))
        marca.addView(texto("Qapaq Qhawak", 19, tinta, true).apply {
            setPadding(dp(10), 0, 0, 0)
        })
        raiz.addView(marca)

        lista = ListView(this).apply {
            divider = null
            isVerticalScrollBarEnabled = true
            itemsCanFocus = true
            setSelector(android.R.color.transparent)
        }
        lista.addHeaderView(cabecera(), null, false)
        lista.addFooterView(pie(), null, false)
        lista.adapter = resultados
        raiz.addView(lista, LinearLayout.LayoutParams(-1, 0, 1f))
        setContentView(raiz)
    }

    override fun onResume() {
        super.onResume()
        revisar()
    }

    override fun onStop() {
        generacion++
        consulta?.cancel(true)
        vistaPrevia?.dismiss()
        super.onStop()
    }

    override fun onDestroy() {
        ejecutor.shutdownNow()
        super.onDestroy()
    }

    private fun revisar() {
        val actual = ++generacion
        consulta?.cancel(true)
        vistaPrevia?.dismiss()
        resultados.mostrar(null)
        alcanceRevision.text = ""
        alcanceRevision.visibility = View.GONE
        botonRevisar.isEnabled = false
        progreso.visibility = View.VISIBLE
        estadoRevision.text = "Consultando el dispositivo…"
        consulta = ejecutor.submit {
            val informe = try {
                Inspector(applicationContext).revisar()
            } catch (_: CancellationException) {
                return@submit
            } catch (_: Exception) {
                null
            } catch (_: UnsatisfiedLinkError) {
                null
            }
            runOnUiThread {
                if (actual != generacion || isDestroyed) return@runOnUiThread
                resultados.mostrar(informe)
                alcanceRevision.text = informe?.let { describirCobertura(it.cobertura) }.orEmpty()
                alcanceRevision.visibility = if (informe == null) View.GONE else View.VISIBLE
                progreso.visibility = View.GONE
                botonRevisar.isEnabled = true
                estadoRevision.text = if (informe == null) {
                    "Revisión incompleta. Toca «Volver a revisar» para reintentar."
                } else {
                    val hora = DateFormat.getTimeInstance(DateFormat.SHORT).format(Date())
                    val resumen = resumir(informe.secciones)
                    "Última revisión · $hora\n${estadoDeRevision(resumen, informe.cobertura)}"
                }
            }
        }
    }

    private fun cabecera() = columna().apply {
        setPadding(dp(16), dp(4), dp(16), dp(8))
        addView(columna().apply {
            background = caja(verde, 18)
            setPadding(dp(20), dp(18), dp(20), dp(16))
            addView(titulo("Revisión del dispositivo", 25, Color.WHITE))
            estadoRevision = texto("", 16, Color.WHITE).apply {
                setPadding(0, dp(8), 0, dp(8))
                accessibilityLiveRegion = View.ACCESSIBILITY_LIVE_REGION_POLITE
            }
            addView(estadoRevision)
            progreso = ProgressBar(this@MainActivity, null, android.R.attr.progressBarStyleHorizontal).apply {
                isIndeterminate = true
                indeterminateTintList = android.content.res.ColorStateList.valueOf(Color.WHITE)
                importantForAccessibility = View.IMPORTANT_FOR_ACCESSIBILITY_NO
            }
            addView(progreso, -1, dp(4))
            botonRevisar = boton("Volver a revisar") { revisar() }.apply {
                setTextColor(verde)
                background = android.graphics.drawable.RippleDrawable(
                    android.content.res.ColorStateList.valueOf(Color.rgb(197, 225, 213)),
                    caja(Color.WHITE, 10),
                    null
                )
            }
            addView(botonRevisar)
        })
        alcanceRevision = texto("", 15, secundario).apply {
            setPadding(dp(4), dp(12), dp(4), dp(4))
            visibility = View.GONE
        }
        addView(alcanceRevision)
    }

    private fun pie() = columna().apply {
        setPadding(dp(20), dp(18), dp(20), dp(24))
        addView(titulo("Alcance de la revisión", 18))
        addView(texto("La app revisa señales e identificadores expuestos por Android; no analiza el contenido de las APK. Un programa malicioso podría pasar inadvertido. Tú decides qué cambiar en Ajustes.", 15, secundario))
        addView(titulo("Después de instalar la APK", 18).apply { setPadding(0, dp(14), 0, 0) })
        addView(texto("Si diste permiso al navegador o al gestor de archivos para instalar apps desconocidas, selecciona esa aplicación y desactiva el permiso.", 15, secundario))
        addView(boton(nombreDestino(INSTALACION_DESCONOCIDA)) { abrir(INSTALACION_DESCONOCIDA) })
    }

    internal fun previsualizar(reporte: ReporteSeguridad): AlertDialog {
        vistaPrevia?.dismiss()
        val compartir = AlertDialog.Builder(this)
            .setTitle(R.string.reporte_vista_previa)
            .setMessage(getString(R.string.reporte_aviso, reporte.texto))
            .setNegativeButton(android.R.string.cancel, null)
            .setPositiveButton(R.string.reporte_elegir_app) { _, _ ->
                try {
                    startActivity(selectorDeReporte(reporte))
                } catch (_: ActivityNotFoundException) {
                    Toast.makeText(this, R.string.reporte_sin_app, Toast.LENGTH_LONG).show()
                } catch (_: SecurityException) {
                    // Un perfil administrado puede impedir compartir hacia otras apps.
                    Toast.makeText(this, R.string.reporte_sin_app, Toast.LENGTH_LONG).show()
                }
            }.create()
        vistaPrevia = compartir
        compartir.setOnDismissListener { if (vistaPrevia === compartir) vistaPrevia = null }
        compartir.show()
        return compartir
    }

    private fun abrir(destino: Destino) {
        val directo = Intent(destino.accion).apply {
            destino.paquete?.let { data = Uri.fromParts("package", it, null) }
        }
        if (intentar(directo)) return
        val mensaje = if (intentar(Intent(Settings.ACTION_SETTINGS))) {
            "Tu dispositivo abrió Ajustes generales. Busca allí la opción indicada."
        } else {
            "Abre los Ajustes del dispositivo manualmente para revisar esta opción."
        }
        Toast.makeText(this, mensaje, Toast.LENGTH_LONG).show()
    }

    private fun intentar(intent: Intent): Boolean {
        return try {
            val destino = resolverAjustes(packageManager, intent) ?: return false
            startActivity(destino)
            true
        } catch (_: ActivityNotFoundException) {
            false
        } catch (_: SecurityException) {
            false
        }
    }

    private sealed class Fila {
        data class Titulo(val nombre: String) : Fila()
        data class Elemento(val hallazgo: Hallazgo) : Fila()
    }

    private inner class Resultados : BaseAdapter() {
        private var filas = emptyList<Fila>()
        private var catalogoConsultado = false
        fun mostrar(revision: Revision?) {
            catalogoConsultado = revision?.cobertura?.catalogoConsultado == true
            filas = revision?.secciones.orEmpty().flatMap { seccion ->
                listOf(Fila.Titulo(seccion.titulo)) + seccion.elementos.map { Fila.Elemento(it) }
            }
            notifyDataSetChanged()
        }
        override fun getCount() = filas.size
        override fun getItem(position: Int) = filas[position]
        override fun getItemId(position: Int) = position.toLong()
        override fun getViewTypeCount() = 2
        override fun getItemViewType(position: Int) = if (filas[position] is Fila.Titulo) 0 else 1
        override fun areAllItemsEnabled() = false
        override fun isEnabled(position: Int) = (filas[position] as? Fila.Elemento)?.hallazgo?.destino != null

        override fun getView(position: Int, convertView: View?, parent: ViewGroup): View =
            when (val fila = getItem(position)) {
                is Fila.Titulo -> (convertView as? TextView ?: titulo("", 21).apply {
                    setPadding(dp(20), dp(18), dp(20), dp(8))
                }).apply { text = fila.nombre }
                is Fila.Elemento -> (convertView as? Tarjeta ?: Tarjeta()).apply {
                    mostrar(fila.hallazgo, catalogoConsultado)
                }
            }
    }

    private inner class Tarjeta : LinearLayout(this@MainActivity) {
        private val indicador = texto("", 14, tinta, true)
        private val nombre = texto("", 18, tinta, true)
        private val detalle = texto("", 15, secundario)
        private val orientacion = texto("", 15, tinta).apply { setPadding(0, dp(6), 0, 0) }
        private var destino: Destino? = null
        private var reporte: ReporteSeguridad? = null
        private val accion = boton("Abrir ajustes") { destino?.let { abrir(it) } }
        private val compartir = boton(getString(R.string.reporte_vista_previa)) {
            // No compartir un resultado anterior mientras se reemplaza la lista.
            if (progreso.visibility != View.VISIBLE) reporte?.let { previsualizar(it) }
        }

        init {
            orientation = VERTICAL
            setPadding(dp(16), 0, dp(16), dp(6))
            addView(columna().apply {
                background = caja(Color.WHITE, 12)
                setPadding(dp(16), dp(12), dp(16), dp(12))
                addView(indicador)
                addView(nombre)
                addView(detalle)
                addView(orientacion)
                addView(accion)
                addView(compartir)
            })
        }
        fun mostrar(h: Hallazgo, catalogoConsultado: Boolean) {
            val (etiqueta, color) = when (h.estado) {
                Estado.CORRECTO -> "Correcto" to Color.rgb(24, 100, 60)
                Estado.REVISAR -> "Revisar" to Color.rgb(163, 44, 36)
                Estado.DESCONOCIDO -> "Sin verificar" to Color.rgb(118, 78, 14)
                Estado.INFORMATIVO -> "Información" to secundario
            }
            indicador.text = etiqueta
            indicador.setTextColor(color)
            nombre.text = h.titulo
            detalle.text = h.detalle
            val alerta = h.alertaApp?.takeIf { h.estado == Estado.REVISAR }
            orientacion.text = alerta?.let { getString(R.string.alerta_orientacion, it.motivo.paso, AVISO_SENAL) }
            orientacion.visibility = if (alerta == null) View.GONE else View.VISIBLE
            reporte = ReporteSeguridad.crear(h, getString(R.string.version_catalogo), catalogoConsultado)
            compartir.visibility = if (reporte == null) View.GONE else View.VISIBLE
            compartir.contentDescription = reporte?.let { getString(R.string.reporte_descripcion, h.titulo) }
            destino = h.destino
            accion.visibility = if (destino == null) View.GONE else View.VISIBLE
            h.destino?.let { accion.text = nombreDestino(it) }
            accion.contentDescription = h.destino?.let { "${nombreDestino(it)} · ${h.titulo}" }
        }
    }

    private fun columna() = LinearLayout(this).apply { orientation = LinearLayout.VERTICAL }
    private fun caja(color: Int, radio: Int) = GradientDrawable().apply {
        cornerRadius = dp(radio).toFloat()
        setColor(color)
    }
    private fun texto(valor: String, tamano: Int, color: Int, negrita: Boolean = false) =
        TextView(this).apply {
            text = valor
            textSize = tamano.toFloat()
            setTextColor(color)
            if (negrita) setTypeface(typeface, Typeface.BOLD)
        }
    private fun titulo(valor: String, tamano: Int, color: Int = tinta) =
        texto(valor, tamano, color, true).apply {
            if (Build.VERSION.SDK_INT >= 28) isAccessibilityHeading = true
        }
    private fun boton(etiqueta: String, alPulsar: () -> Unit) =
        Button(this, null, android.R.attr.borderlessButtonStyle).apply {
            text = etiqueta
            isAllCaps = false
            setTextColor(verde)
            minHeight = dp(48)
            setOnClickListener { alPulsar() }
        }
    private fun dp(valor: Int) = (valor * resources.displayMetrics.density).roundToInt()
}

/** Solo se entrega la URI al componente de Ajustes que Android identifica en este dispositivo. */
@Suppress("DEPRECATION")
internal fun resolverAjustes(pm: PackageManager, solicitud: Intent): Intent? {
    val filtros = PackageManager.MATCH_SYSTEM_ONLY or PackageManager.MATCH_DEFAULT_ONLY
    val paquetesDeAjustes = pm.queryIntentActivities(Intent(Settings.ACTION_SETTINGS), filtros)
        .map { it.activityInfo }
        .filter { it.exported && it.packageName != "android" }
        .map { it.packageName }.toSet()
    val actividad = pm.queryIntentActivities(solicitud, filtros)
        .map { it.activityInfo }
        .firstOrNull { it.exported && it.packageName in paquetesDeAjustes } ?: return null
    return Intent(solicitud).setComponent(ComponentName(actividad.packageName, actividad.name))
}

/** Entrega solo el texto confirmado al selector del sistema, sin archivos, URI ni destinatario. */
internal fun selectorDeReporte(reporte: ReporteSeguridad): Intent = Intent.createChooser(
    Intent(Intent.ACTION_SEND).apply {
        type = "text/plain"
        putExtra(Intent.EXTRA_TEXT, reporte.texto)
    },
    null
)
