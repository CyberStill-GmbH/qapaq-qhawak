# Qapaq Qhawak

App Android de revisión de seguridad del teléfono. Dominio y casos de uso en Rust (`nucleo/`). Kotlin es interfaz y adaptadores (`android/`).

## Arquitectura

- `dominio` no depende de nada del proyecto. `aplicacion` depende de `dominio`. `puente-ffi` depende de ambos.
- `funcionalidades/*` dependen solo de `core/*`.
- `puente-ffi` también depende de `motor`, `deteccion-aplicacion` y `deteccion-dominio`, de `deteccion/nucleo-rust`. Los demás crates de `nucleo/`, no.
- Solo `adaptadores/sistema-android` depende del recolector, `:deteccion:*`.
- `adaptadores/*` implementan acceso a Android y almacenamiento. No dependen de la interfaz.
- Solo `android/app` conecta los módulos.
- El único módulo Kotlin que conoce UniFFI es `core/puente-nucleo`.
- Variantes `personal` y `gestionada`, con `applicationId` distinto. Personal no lleva `INTERNET`.
- `gestionadaRelease` permanece deshabilitada hasta tener tenant, servicio de vinculación y adaptadores reales.
- Adaptadores falsos solo en debug.

## Diseño

- Tema oscuro único y tokens en `core/diseno`. Ninguna pantalla usa colores, tamaños o radios sueltos.
- Textos visibles en `strings.xml`.
- Movimiento de 150 a 300 ms. Respetar quitar animaciones. Las alertas no parpadean.
- P05 Inicio está en implementación. El resto de P01–P13 sigue provisional hasta su fase.
- P11 se abre solo con un hallazgo confirmado de clasificación `software_espia`.
- No modificar `deteccion/` ni `.github/workflows/deteccion.yml` desde una rama de interfaz. El motor de detección se conecta por el puerto `MotorDeteccion`. Las reglas se escriben en `deteccion/reglas/` y nunca en `nucleo/`.
- Cada compilación usa un solo motor: desarrollo, el nuevo; publicación, el anterior hasta que se apruebe el cambio. Se elige en `MotorDeEstaCompilacion.kt`.

## Seguridad

- El inventario completo de apps no sale del teléfono.
- `allowBackup=false` y `dataExtractionRules` excluyen todo.
- Validar longitud y formato en Rust. Sanitizar etiquetas antes de mostrarlas.
- Secretos propios con Android Keystore AES-GCM. No usar EncryptedSharedPreferences.
- Qhawak se reconoce a sí misma por paquete y certificado de firma.
