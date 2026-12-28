# Verificación en Android

Este documento enumera comandos y pruebas que existen en el repositorio. No registra una ejecución nueva ni un resultado de CI.

## Pruebas en el equipo de compilación

```sh
cargo fmt --manifest-path nucleo/Cargo.toml --all -- --check
python3 scripts/cargo_test_junit.py
cargo clippy --locked --manifest-path nucleo/Cargo.toml --workspace --all-targets -- -D warnings
cargo tree --locked --manifest-path nucleo/Cargo.toml -i basic-toml -e normal,build
cargo install cargo-audit --version 0.23.0 --locked
cargo audit --file nucleo/Cargo.lock
python3 scripts/comprobar_dependencias.py
./gradlew :android:app:assemblePersonalDebug :android:app:assembleGestionadaDebug :android:app:assemblePersonalRelease :android:app:assemblePersonalDebugAndroidTest :android:app:assembleGestionadaDebugAndroidTest :android:core:diseno:verifyPaparazziDebug :android:funcionalidades:inicio:verifyPaparazziDebug :android:funcionalidades:hallazgos:verifyPaparazziDebug :android:funcionalidades:accesos:verifyPaparazziDebug :android:funcionalidades:ajustes:verifyPaparazziDebug :android:funcionalidades:avisos:verifyPaparazziDebug :android:funcionalidades:bienvenida:verifyPaparazziDebug :android:funcionalidades:inicio:testDebugUnitTest :android:funcionalidades:bienvenida:testDebugUnitTest :android:funcionalidades:hallazgos:testDebugUnitTest :android:funcionalidades:accesos:testDebugUnitTest :android:funcionalidades:ajustes:testDebugUnitTest :android:core:diseno:testDebugUnitTest :android:adaptadores:sistema-android:testDebugUnitTest :android:core:navegacion:testDebugUnitTest :android:app:lintPersonalDebug :android:app:lintGestionadaDebug
python3 scripts/comprobar_manifiesto.py
bash scripts/demostrar_gestionada_release.sh
python3 scripts/inspeccionar_apk.py debug android/app/build/outputs/apk/personal/debug/app-personal-debug.apk android/app/build/outputs/apk/gestionada/debug/app-gestionada-debug.apk
python3 scripts/inspeccionar_apk.py release android/app/build/outputs/apk/personal/release/app-personal-release-unsigned.apk
python3 scripts/comprobar_clases_release.py android/app/build/outputs/apk/personal/release/app-personal-release-unsigned.apk android/app/build/outputs/mapping/personalRelease/mapping.txt android/app/build/outputs/apk/personal/debug/app-personal-debug.apk
bash scripts/escanear_secretos.sh
```

Paparazzi compara las previas de botones y tarjetas en `android/core/diseno`, las capturas de P05 en `android/funcionalidades/inicio` y las de P06, P09 y P10 en `android/funcionalidades/hallazgos`. Esas capturas se contrastan con los PNG de `src/test/snapshots/images`, no con `docs/diseno/referencia/pantallas/05-inicio.png`. El manifiesto fusionado de `personalDebug` y `personalRelease` no declara `INTERNET`. `personalRelease` no es depurable. `gestionadaDebug` sí declara `INTERNET`. `assembleGestionadaRelease` falla porque la variante sigue deshabilitada y Gradle no crea esa tarea.

`personalRelease` se ensambla sin firmar. `scripts/inspeccionar_apk.py` abre la APK y rechaza `ObservacionFalsa`, `pe.qapaq.prueba`, el módulo `core/pruebas` y el texto de desarrollo. `scripts/comprobar_clases_release.py` busca en el DEX el paquete `pe.qapaq.qhawak.core.pruebas` y la clase `ObservacionFalsa`. Si R8 ofuscó el nombre, el mapa `mapping.txt` de `personalRelease` da el nombre que habría quedado en el DEX. La misma búsqueda debe encontrar la clase en `personalDebug`. También revisa la alineación ELF de todas las `.so` de 64 bits, incluida `libjnidispatch.so`, y la alineación de esas bibliotecas dentro del APK. El texto «Desarrollo» vive solo en `android/funcionalidades/inicio/src/debug/res/values/strings.xml`.

`allowBackup=false`. `dataExtractionRules` excluye `root`, `file`, `database`, `sharedpref` y `external` en copia en la nube y en transferencia entre dispositivos. `fullBackupContent` excluye los mismos dominios.

Gitleaks 8.30.1 recorre todo el historial. El script trae todas las ramas de `origin`, exige que ningún commit de esas ramas falte en el historial local y que el número de commits escaneados coincida con `git rev-list --all`. En un evento `pull_request`, ese total puede incluir el commit de merge de la PR, además de todos los commits de las ramas remotas. El script comprueba el sha256 `551f6fc83ea457d62a0d98237cbad105af8d557003051f41f3e7ca7b3f2470eb` del archivo `gitleaks_8.30.1_linux_x64.tar.gz`. Si hay un hallazgo, CI informa regla, archivo, línea y commit, sin el valor.

`RUSTSEC-2026-0374` afecta a `basic-toml` 0.1.10. `cargo tree -i basic-toml` lo muestra bajo `askama_derive`, proc-macro de `uniffi_bindgen`. La excepción está solo para ese aviso en `.cargo/audit.toml` y `nucleo/.cargo/audit.toml`, con revisión prevista el 2027-03-26.

El flujo [`.github/workflows/android.yml`](../.github/workflows/android.yml) incluye `verifyPaparazziDebug` y `testDebugUnitTest` de inicio y de hallazgos. En el emulador, `scripts/probar_instrumentadas.sh` ejecuta la instrumentación de `personalDebug` y `gestionadaDebug` tres veces y guarda los XML de cada pasada en `entregables/informes/pasada-1`, `pasada-2` y `pasada-3`. El runner del emulador lanza cada línea del `script` con `sh -c`, así que el bucle vive en ese archivo.

## Pruebas instrumentadas

En un dispositivo de pruebas o un emulador desbloqueado:

```sh
./gradlew :android:app:connectedPersonalDebugAndroidTest :android:app:connectedGestionadaDebugAndroidTest
```

Gradle guarda el informe HTML bajo `android/app/build/reports/androidTests/connected/` y los resultados XML bajo `android/app/build/outputs/androidTest-results/connected/`. CI publica esos XML, los de las pruebas unitarias y `entregables/informes/cargo-test.xml`. [Guía de pruebas de Android](https://developer.android.com/studio/test/command-line?hl=es-419)

## Equivalencia con main `9bb34bd`

| Comprobación original | Prueba en `9bb34bd` | Prueba actual |
| --- | --- | --- |
| Catálogo de control remoto | `identifica_todos_los_paquetes_de_control_remoto` | La misma prueba en `nucleo/crates/dominio/src/catalogo.rs`. |
| Catálogo de accesibilidad | `reconoce_los_identificadores_de_accesibilidad_catalogados` | La misma prueba en `catalogo.rs`. |
| Coincidencia exacta | `exige_coincidencia_completa_y_respeta_mayusculas` | La misma prueba en `catalogo.rs`. |
| Lote con posiciones, duplicados y desconocidos | `conserva_posiciones_duplicados_y_desconocidos_en_el_lote_jni` | La misma prueba en `catalogo.rs`. Ya no cruza JNI. |
| Cancelar la consulta | `unaRevisionCanceladaLiberaElHiloDeConsulta` | La misma prueba instrumentada. Cancela la corrutina de `RecolectorObservacion` antes de consultar el perfil. |
| Destinos de Ajustes | `dirigeLaNavegacionSoloAComponentesExplicitosDeAjustes` | La misma prueba, otra vez con la comprobación del paquete de Ajustes resuelto. |
| Sanitizar etiquetas | `conservaLasLetrasOriginalesYQuitaLosControlesDeDireccion` | Sigue instrumentada: mete la etiqueta con controles en una observación real y lee el hallazgo por UniFFI. También está `conserva_letras_y_quita_controles_de_direccion` en `texto.rs`. |
| Abrir desde el lanzador | `abreDesdeElLanzadorYPresentaLaRevision` | `abreDesdeElLanzadorYPresentaLaMarca` abre la actividad y, con la automatización de accesibilidad activa, espera hasta 15 s a que la cabecera de Inicio muestre «Qapaq Qhawak» y «Avisos». El splash también muestra la marca, así que la prueba exige la cabecera de Inicio. |
| Consultar el perfil real | `consultaElPerfilYAsociaLosPendientesConAjustes` | `recolectaElPerfilYElNucleoDevuelveResumen` recolecta el perfil del emulador, ejecuta `EjecutarRevision` y `ObtenerResumen` por UniFFI y comprueba hallazgos de depuración, accesibilidad, administración, control remoto y origen. Los destinos de Ajustes siguen en la prueba de navegación. |
| Cargar el clasificador nativo | `cargaLaBibliotecaNativaYConservaElOrdenDelLote` | `cargaUniffiYConservaLasMarcasDelCatalogo` clasifica el mismo lote por UniFFI y exige las marcas `1, 2, 0, 0, 1`. |

Ninguna prueba de `9bb34bd` desaparece sin esta fila.

## Cobertura automatizada

| Requisitos o pantalla | Prueba | Qué comprueba |
| --- | --- | --- |
| FN-01 a FN-07 | `recolectaElPerfilYElNucleoDevuelveResumen` | Recolecta el perfil actual, ejecuta `EjecutarRevision` por UniFFI y comprueba que `ObtenerResumen` lee el mismo resultado. |
| FN-03, FN-05, NFN-03 | `cargaUniffiYConservaLasMarcasDelCatalogo` | Carga UniFFI en Android y conserva las marcas del lote. |
| FN-07 | `dirigeLaNavegacionSoloAComponentesExplicitosDeAjustes` | Resuelve una actividad del sistema, descarta el paquete de la aplicación y comprueba la URI cuando hay una ficha específica. |
| NFN-04, NFN-07 | `conservaLasLetrasOriginalesYQuitaLosControlesDeDireccion` | Comprueba texto con controles bidireccionales a través del núcleo. |
| NFN-06 | `abreDesdeElLanzadorYPresentaLaMarca` | Abre la actividad principal y comprueba la cabecera de Inicio, no solo la marca del splash. |
| NFN-02, NFN-05 | `unaRevisionCanceladaLiberaElHiloDeConsulta` | Una corrutina cancelada no entrega el perfil. |
| Ventana segura | `inicioNoDejaFlagSecureFijoYElMecanismoCubreDialogos` | En Inicio, `FLAG_SECURE` no queda fijo. El mecanismo lo aplica y lo retira en la actividad y en un diálogo. |
| Ventana segura | `PoliticaVentanaSeguraTest` | Solo las rutas `sesion`, `alerta` y `vincular` piden ventana segura. |
| Sistema de diseño | `botones` y `tarjetas` | Captura Paparazzi de las previas de `core/diseno`. |
| Resumen | `cuenta_apps_unicas_aunque_tengan_varios_accesos` | Dos hallazgos de acceso del mismo paquete cuentan como una app. |
| Resumen | `no_cuenta_hallazgos_que_no_son_acceso` | Un hallazgo de tipo app no suma a `apps_con_accesos_sensibles`. |
| Resumen | `informa_solo_accesibilidad_y_administracion` | El resumen declara que solo se comprobaron accesibilidad y administración. |
| P05 estado | `InicioEstadoTest` | Nunca revisado, revisando sin resumen, urgente, sin urgentes, incompleta, error que conserva el resumen, conteo parcial y `unSoloUrgente`. |
| P05 ViewModel | `InicioViewModelTest` | Restaura DataStore, ignora el doble toque, conserva el resumen si falla una revisión posterior y guarda `appsConAccesosSensibles`. |
| P05 fecha | `FechaRevisionTest` | Con locale `es-PE` y zona `America/Lima`, el texto empieza por «Hoy,» y contiene `09:41`. El cambio de día pasa a «Ayer,». La misma hora UTC cambia de día según la zona. |
| P05 captura | `InicioCapturaTest` | Paparazzi de nunca, revisando, urgente, sin urgentes, incompleta y error en 360 × 640; los mismos estados en 412 × 915; los mismos en 360 × 640 con fuente 200 %. |
| P05 instrumentada | `talkBackLeeLaTarjetaYLaCampana` | La campana se lee «Avisos». Tras revisar, hay una sola tarjeta urgente cuya descripción incluye gravedad, texto y «Abrir». La métrica de apps incluye «Conteo parcial». |
| P05 instrumentada | `fuenteAlDoblePorCientoSigueMostrandoRevisarAhora` | Tras poner `fontScale = 2`, desplaza hasta «Revisar ahora», comprueba que se muestra y lo pulsa. |
| P05 instrumentada | `rotacionConservaElUltimoResultadoVisible` | Pulsa «Revisar ahora», espera el resultado y, tras `recreate`, comprueba el mismo resultado. |
| P05 instrumentada | `rotacionDuranteRevisionNoLaReiniciaNiLaDuplica` | Recrea la actividad durante la revisión y comprueba un solo «Última revisión». |
| P05 instrumentada | `cierreDeActividadRestauraElResultadoSinReiniciarLaRevision` | Cierra la actividad, la vuelve a abrir y restaura el resultado guardado sin relanzar la revisión. |
| P05 instrumentada | `cierreDuranteRevisionNoRelanzaLaRevisionAlVolver` | Cierra la actividad durante la revisión. Al volver, Inicio no arranca otra revisión sola. |

Archivos:

- `android/funcionalidades/inicio/src/test/java/pe/qapaq/qhawak/funcionalidades/inicio/InicioEstadoTest.kt`
- `android/funcionalidades/inicio/src/test/java/pe/qapaq/qhawak/funcionalidades/inicio/InicioViewModelTest.kt`
- `android/funcionalidades/inicio/src/test/java/pe/qapaq/qhawak/funcionalidades/inicio/FechaRevisionTest.kt`
- `android/funcionalidades/inicio/src/test/java/pe/qapaq/qhawak/funcionalidades/inicio/InicioCapturaTest.kt`
- `android/app/src/androidTest/java/pe/qapaq/qhawak/InicioP05InstrumentadaTest.kt`
- `android/app/src/androidTest/java/pe/qapaq/qhawak/BienvenidaInstrumentadaTest.kt`
- `android/app/src/androidTest/java/pe/qapaq/qhawak/RevisionInstrumentadaTest.kt`
- `android/funcionalidades/bienvenida/src/test/java/pe/qapaq/qhawak/funcionalidades/bienvenida/DestinoArranqueTest.kt`
- `android/funcionalidades/bienvenida/src/test/java/pe/qapaq/qhawak/funcionalidades/bienvenida/BienvenidaCapturaTest.kt`
- `nucleo/crates/dominio/src/resumen.rs`

`InicioCapturaTest` monta `InicioPantalla` con `AccionesInicio()` vacío y una `BarraNavegacion` de prueba. No recorre la navegación real de `MainActivity`.

`InicioP05InstrumentadaTest` borra DataStore y vuelve a crear la actividad antes de cada prueba. El emulador de CI usa la piel 320 × 640, más estrecha que 360 × 640. Las pruebas desplazan hasta el control antes de afirmar que se muestra o de pulsarlo. El cierre de actividad aproxima el cierre del proceso: no mata el proceso de Android.

El flujo de integración prueba el núcleo, ensambla las APK, inspecciona `personalRelease`, verifica alineación y ejecuta tres veces la instrumentación de `personalDebug` y `gestionadaDebug` en un emulador x86_64 con API 35. [Flujo de integración](../.github/workflows/android.yml) · [Pruebas instrumentadas](../android/app/src/androidTest/java/pe/qapaq/qhawak/RevisionInstrumentadaTest.kt) · [Pruebas de P05](../android/app/src/androidTest/java/pe/qapaq/qhawak/InicioP05InstrumentadaTest.kt) · [Pruebas de catálogo](../nucleo/crates/dominio/src/catalogo.rs)

## JNI anterior

`libqhawak.so` exporta símbolos UniFFI. No exporta `Java_pe_qapaq_qhawak_*` ni `JNI_OnLoad`. No hay `Motor.kt` ni `System.loadLibrary` del puente anterior. `clasificar_lote` sigue en Rust como función de dominio y de prueba. `libjnidispatch.so` de JNA sí carga por JNI: es el cargador de UniFFI, no el clasificador anterior. Para retirar `clasificar_lote` basta borrar esa función y su prueba; el contrato de lote con bytes cero ya no lo usa la aplicación.

## TalkBack en un teléfono

Esto no lo ejecuta CI. La guía, con la frase exacta de cada lectura, está en [prueba-manual-talkback.md](calidad/prueba-manual-talkback.md).

## Matriz de aceptación manual

Usa un teléfono de pruebas con el que puedas cambiar las opciones y anota fabricante, modelo, API, ABI y revisión Git. Registra para cada fila el valor observado en Ajustes, el texto del informe y el resultado.

| Caso | Preparación y acción | Criterio de aceptación |
| --- | --- | --- |
| USB | Compara el interruptor activado y desactivado. Vuelve desde Opciones de desarrollador tras cada cambio. | En API 26–36, urgente al leer uno y correcto al leer cero. En API 37+, una lectura cero queda sin verificar. La revisión se actualiza al pulsar Revisar ahora. |
| Depuración inalámbrica | En API 30+, conéctate a una red Wi-Fi de pruebas y conmuta la opción en Ajustes. Repite en un emulador API 26–29. | Si el ajuste es legible, el valor coincide con Ajustes. En un sistema que omite el valor aparece «No comprobable». En API 26–29 no aplica. |
| Accesibilidad | Activa un servicio conocido del catálogo, por ejemplo TalkBack. Contrasta con un servicio de prueba propio cuyo paquete esté fuera del catálogo. | El conocido se identifica como informativo. El otro queda por revisar. Ambos pueden sumar en «Apps con accesos sensibles» de P05 si el estado no es correcto. |
| Administración | En un dispositivo de laboratorio con un administrador ya configurado, contrasta sus componentes con Seguridad. | La lista refleja el perfil en uso. Esos paquetes pueden sumar en la métrica de apps de P05. |
| Control remoto | Compara un perfil vacío con otro que tenga una app del catálogo, por ejemplo AnyDesk. | Aparece el identificador exacto. El hallazgo queda por revisar y no abre P11. No suma a apps con accesos sensibles: el tipo es `app`. |
| Instalador | Contrasta una app instalada por Play, otra instalada por una tienda diferente y una con instalador ausente. | La de Play queda fuera de los pendientes de origen. El instalador distinto figura por nombre. La fuente ausente queda sin verificar. Qhawak no se marca si coinciden paquete y certificado. |
| P05 Inicio | En un perfil sin revisión, abre la app. Pulsa Revisar ahora. Prueba campana, métricas y, si hay urgentes, la tarjeta. Sube la fuente al 200 %. | Se ven los estados de [P05-inicio.md](diseno/pantallas/P05-inicio.md). Los destinos de P06, P07 y P09 siguen provisionales. Anota si «Revisar ahora» queda fuera de vista al 200 %. |
| Navegación | Recorre las cuatro pestañas y un destino provisional desde Inicio. | Inicio muestra P05. Hallazgos, Apps y accesos y Ajustes siguen provisionales. Atrás desde el provisional vuelve. P06, P09 y P10 no están implementadas. |
| Ciclo de vida y accesibilidad | Gira el teléfono durante una revisión y pulsa «Revisar ahora». Aumenta el tamaño del texto. | La revisión vigente finaliza. Los estados de Inicio tienen texto además de color. |
