# Verificación en Android

Este documento enumera comandos y pruebas que existen en el repositorio. No registra una ejecución nueva ni un resultado de CI.

## Pruebas en el equipo de compilación

```sh
cargo fmt --manifest-path nucleo/Cargo.toml --all -- --check
cargo test --locked --manifest-path nucleo/Cargo.toml
cargo clippy --locked --manifest-path nucleo/Cargo.toml --workspace --all-targets -- -D warnings
python3 scripts/comprobar_dependencias.py
./gradlew :android:app:assemblePersonalDebug :android:app:assembleGestionadaDebug :android:app:assemblePersonalDebugAndroidTest :android:core:diseno:verifyPaparazziDebug :android:funcionalidades:inicio:verifyPaparazziDebug :android:funcionalidades:inicio:testDebugUnitTest :android:core:navegacion:testDebugUnitTest :android:app:lintPersonalDebug :android:app:lintGestionadaDebug
python3 scripts/comprobar_manifiesto.py
```

Paparazzi compara las previas de botones y tarjetas en `android/core/diseno` y las capturas de P05 en `android/funcionalidades/inicio`. Esas capturas se contrastan con los PNG de `src/test/snapshots/images`, no con `docs/diseno/referencia/pantallas/05-inicio.png`. El manifiesto fusionado de `personalDebug` no debe declarar `INTERNET`. `gestionadaDebug` sí lo declara.

El flujo [`.github/workflows/android.yml`](../.github/workflows/android.yml) incluye `verifyPaparazziDebug` y `testDebugUnitTest` del módulo inicio.

## Pruebas instrumentadas

En un dispositivo de pruebas o un emulador desbloqueado:

```sh
./gradlew :android:app:connectedPersonalDebugAndroidTest
```

Gradle guarda el informe HTML bajo `android/app/build/reports/androidTests/connected/` y los resultados XML bajo `android/app/build/outputs/androidTest-results/connected/`. [Guía de pruebas de Android](https://developer.android.com/studio/test/command-line?hl=es-419)

## Cobertura automatizada

| Requisitos o pantalla | Prueba | Qué comprueba |
| --- | --- | --- |
| FN-01 a FN-07 | `recolectaElPerfilYElNucleoDevuelveResumen` | Recolecta el perfil actual, ejecuta `EjecutarRevision` por UniFFI y comprueba que `ObtenerResumen` lee el mismo resultado. |
| FN-07 | `dirigeLaNavegacionSoloAComponentesExplicitosDeAjustes` | Resuelve una actividad del sistema, descarta el paquete de la aplicación y comprueba la URI cuando hay una ficha específica. |
| NFN-06 | `abreDesdeElLanzadorYPresentaLaMarca` | Abre la actividad principal y comprueba que el contenido se muestra. |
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
- `android/app/src/androidTest/java/pe/qapaq/qhawak/RevisionInstrumentadaTest.kt`
- `nucleo/crates/dominio/src/resumen.rs`

`InicioCapturaTest` monta `InicioPantalla` con `AccionesInicio()` vacío y una `BarraNavegacion` de prueba. No recorre la navegación real de `MainActivity`.

`InicioP05InstrumentadaTest` borra DataStore y vuelve a crear la actividad antes de cada prueba. El emulador de CI usa la piel 320 × 640, más estrecha que 360 × 640. Las pruebas desplazan hasta el control antes de afirmar que se muestra o de pulsarlo. El cierre de actividad aproxima el cierre del proceso: no mata el proceso de Android.

El flujo de integración prueba el núcleo en el equipo de compilación, ensambla las APK de las dos variantes, verifica la firma, busca `libqhawak.so` en las cuatro ABI y comprueba la alineación de 16 KB. La instrumentación se ejecuta en un emulador x86_64 con API 35 cuando hay KVM. [Pruebas de catálogo](../nucleo/crates/dominio/src/catalogo.rs)

La matriz siguiente cubre lo que requiere una configuración controlada o un dispositivo real. [Criterios FN y NFN](requisitos.md)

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
