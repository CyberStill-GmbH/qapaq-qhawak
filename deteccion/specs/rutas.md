# Rutas de cada capacidad

**En breve.** Un commit que cambia uno de estos archivos cambia también la carpeta de su capacidad, o dice en el mensaje `Sin cambio de comportamiento: motivo`. Lo comprueba el CI con `qhawak-lab revisar-commits`, desde el commit que añadió esta tabla. Mira los commits de cada push: si uno falla, el siguiente push no lo repite, pero el fallo queda a la vista.

Los archivos que reúnen varias capacidades, como `casos.rs`, `LectorDeApp.kt` o `Contrato.kt`, no están: exigirían cambiar todas a la vez. Ahí decide quien revisa.

| Ruta | Capacidad |
| --- | --- |
| `nucleo-rust/crates/analisis-apk/src/` | S01 |
| `nucleo-rust/crates/dominio/src/analisis.rs` | S01 |
| `nucleo-rust/crates/aplicacion/src/analisis.rs` | S01 |
| `recolector-android/android/src/main/kotlin/pe/qapaq/qhawak/deteccion/recolector/android/ArchivosDeApp.kt` | S01 |
| `nucleo-rust/crates/dominio/src/detalle.rs` | S02 |
| `nucleo-rust/crates/dominio/src/perfil.rs` | S02 |
| `nucleo-rust/crates/aplicacion/src/contrato/detalle.rs` | S02 |
| `recolector-android/nucleo/src/main/kotlin/pe/qapaq/qhawak/deteccion/recolector/modelo/Detalle.kt` | S02 |
| `recolector-android/android/src/main/kotlin/pe/qapaq/qhawak/deteccion/recolector/android/LectorDeDetalle.kt` | S02 |
| `nucleo-rust/crates/aplicacion/src/contrato/perfil.rs` | S02 |
| `nucleo-rust/crates/correlacion/src/` | S03 |
| `nucleo-rust/crates/dominio/src/linea_base.rs` | S03 |
| `nucleo-rust/crates/aplicacion/src/contrato/linea_base.rs` | S03 |
| `nucleo-rust/crates/dominio/src/grafo.rs` | S03 |
| `nucleo-rust/crates/dominio/src/indicio.rs` | S03 |
| `nucleo-rust/crates/correlacion/src/historias.rs` | S04 |
| `nucleo-rust/crates/dominio/src/cadena.rs` | S04 |
| `nucleo-rust/crates/dominio/src/tiempo.rs` | S04 |
| `nucleo-rust/crates/reglas/src/cadena.rs` | S04 |
| `nucleo-rust/crates/aplicacion/src/contrato/historias.rs` | S04 |
| `reglas/cadenas/` | S04 |
| `nucleo-rust/crates/dominio/src/respuesta.rs` | S10 |
| `nucleo-rust/crates/dominio/src/ficha.rs` | S10 |
| `nucleo-rust/crates/dominio/src/grupo.rs` | S10 |
| `nucleo-rust/crates/aplicacion/src/respuesta.rs` | S10 |
| `nucleo-rust/crates/aplicacion/src/contrato/casos.rs` | S10 |
| `recolector-android/android/src/main/kotlin/pe/qapaq/qhawak/deteccion/recolector/android/AjustesAndroid.kt` | S10 |
| `nucleo-rust/crates/similitud/src/` | S05 |
| `familias/` | S06 |
| `nucleo-rust/crates/reglas/src/familias.rs` | S06 |
| `nucleo-rust/crates/dominio/src/estado.rs` | S08 |
| `nucleo-rust/crates/aplicacion/src/soc.rs` | S12 |
| `nucleo-rust/crates/dominio/src/comprobacion.rs` | S11 |
| `nucleo-rust/crates/aplicacion/src/comprobacion.rs` | S11 |
| `recolector-android/android/src/main/kotlin/pe/qapaq/qhawak/deteccion/recolector/android/RetiradaAndroid.kt` | S11 |
| `nucleo-rust/crates/dominio/src/propia.rs` | S07 |
| `recolector-android/android/src/main/kotlin/pe/qapaq/qhawak/deteccion/recolector/android/QhawakAndroid.kt` | S07 |
| `nucleo-rust/crates/aplicacion/src/cache.rs` | S09 |
| `nucleo-rust/crates/aplicacion/src/profunda.rs` | S09 |
| `nucleo-rust/crates/aplicacion/src/contrato/cache.rs` | S09 |
| `nucleo-rust/crates/dominio/src/desfase.rs` | S09 |
| `../nucleo/crates/puente-ffi/src/traduccion.rs` | S13 |
| `../nucleo/crates/puente-ffi/src/deteccion_ffi.rs` | S13 |
| `../nucleo/crates/puente-ffi/src/respuesta_ffi.rs` | S13 |
| `../nucleo/crates/puente-ffi/src/almacenes.rs` | S13 |
| `../android/adaptadores/sistema-android/src/main/java/pe/qapaq/qhawak/adaptadores/sistema/RecolectorDeteccion.kt` | S13 |
| `../android/adaptadores/almacenamiento/src/main/java/pe/qapaq/qhawak/adaptadores/almacenamiento/FormatoRevision.kt` | S13 |
| `../android/app/src/main/java/pe/qapaq/qhawak/MotorDeEstaCompilacion.kt` | S13 |
