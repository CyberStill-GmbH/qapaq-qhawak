package pe.qapaq.qhawak.deteccion.recolector.android

import android.annotation.SuppressLint
import android.annotation.TargetApi
import android.content.pm.PackageManager
import android.content.pm.SigningInfo
import android.os.Build
import pe.qapaq.qhawak.deteccion.recolector.modelo.Certificados
import pe.qapaq.qhawak.deteccion.recolector.modelo.Lectura
import pe.qapaq.qhawak.deteccion.recolector.modelo.Motivo

/** Antes de Android 9 no existe. */
internal fun PackageManager.firma(paquete: String): Lectura<SigningInfo> {
    if (Build.VERSION.SDK_INT < Build.VERSION_CODES.P) return Lectura.NoComprobable(Motivo.VERSION_ANDROID)
    val firma = leer { getPackageInfo(paquete, PackageManager.GET_SIGNING_CERTIFICATES).signingInfo }
    return if (firma is Lectura.Ausente) Lectura.NoComprobable(Motivo.ERROR_LECTURA) else firma
}

@SuppressLint("PackageManagerGetSignatures")
@Suppress("DEPRECATION")
internal fun PackageManager.certificados(paquete: String, firma: Lectura<SigningInfo>): Lectura<Certificados> {
    val lectura = if (Build.VERSION.SDK_INT >= Build.VERSION_CODES.P) {
        firma.dato(::certificadosDe)
    } else {
        leer {
            getPackageInfo(paquete, PackageManager.GET_SIGNATURES).signatures
                ?.let { firmas -> Certificados.de(firmas.map { it.toByteArray() }) }
        }
    }
    // Toda app instalada está firmada.
    return if (lectura is Lectura.Ausente) Lectura.NoComprobable(Motivo.ERROR_LECTURA) else lectura
}

@TargetApi(Build.VERSION_CODES.P)
internal fun certificadosDe(firma: SigningInfo): Certificados? =
    firma.apkContentsSigners?.let { firmas -> Certificados.de(firmas.map { it.toByteArray() }) }
