package pe.qapaq.qhawak.funcionalidades.bienvenida

import pe.qapaq.qhawak.core.navegacion.Rutas

fun destinoTrasSplash(bienvenidaVista: Boolean): String =
    if (bienvenidaVista) Rutas.INICIO else Rutas.BIENVENIDA
