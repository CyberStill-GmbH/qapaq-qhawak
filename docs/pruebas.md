# Verificación en Android

La verificación tiene tres niveles automáticos y una matriz manual. Las pruebas Rust cubren el catálogo, el lote y la contención de pánicos. Las pruebas JVM cubren las reglas que convierten una lectura en un hallazgo. Las pruebas instrumentadas cubren las lecturas reales de Android, la biblioteca nativa cargada y la actividad. La matriz manual cubre lo que depende del teléfono. [ADR 0003](adr/0003-reglas-en-la-jvm.md) · [ADR 0004](adr/0004-verificacion-por-capas.md)

## Pruebas Rust

Se ejecutan en el equipo con la cadena fijada en `rust-toolchain.toml`. No requieren Android ni Gradle. [Guía del motor](motor.md)

```sh
cargo test --locked --manifest-path native/Cargo.toml
```

| Requisitos | Prueba | Qué comprueba |
| --- | --- | --- |
| FN-05 | `identifica_todos_los_paquetes_de_control_remoto` | Cada identificador de control remoto del catálogo devuelve `CONTROL_REMOTO`. |
| FN-03 | `reconoce_los_identificadores_de_accesibilidad_catalogados` | Cada identificador de accesibilidad devuelve `ACCESIBILIDAD`. |
| FN-03, FN-05 | `exige_coincidencia_completa_y_respeta_mayusculas` | Prefijos, sufijos, otra capitalización y la cadena vacía devuelven `NINGUNA`. |
| NFN-03 | `conserva_posiciones_duplicados_y_desconocidos_en_el_lote_jni` | El lote conserva el orden, los duplicados y los desconocidos. |
| NFN-03 | `las_marcas_son_bits_disjuntos` | `NINGUNA` vale cero y las otras marcas son potencias de dos distintas. [ADR 0005](adr/0005-contrato-de-marcas.md) |
| NFN-03 | `un_lote_de_un_elemento_devuelve_una_marca` | Un lote sin separador devuelve una sola marca. |
| NFN-03 | `un_separador_final_produce_una_entrada_vacia_sin_coincidencia` | Un separador al final cuenta como una entrada vacía sin coincidencia. |
| NFN-03 | `acepta_bytes_no_ascii_sin_coincidir` | Bytes UTF-8 fuera de ASCII se procesan sin error y sin coincidencia. |
| NFN-08 | `un_panico_se_contiene_y_un_error_se_conserva` | `proteger` convierte un pánico en `Fallo::Panico`, conserva un error como `Fallo::Error` y deja pasar un resultado correcto. |
| FN-03, FN-05 | `propiedad_solo_coincide_un_identificador_identico` | 20 000 variantes cercanas a entradas reales, con semilla fija, solo coinciden si son idénticas a una entrada. |
| NFN-03 | `propiedad_el_lote_equivale_a_clasificar_cada_elemento` | 2000 lotes aleatorios con semilla fija dan las mismas marcas que clasificar cada elemento. |
| NFN-09 | `catalogo::tests::esta_ordenado_por_bytes_y_sin_duplicados` | Las entradas están en orden estricto por bytes. |
| NFN-09 | `catalogo::tests::cada_entrada_es_valida_y_documenta_su_fuente` | Cada entrada tiene identificador válido, marca conocida, producto y fuente `https://`. Una fuente de Google Play termina en `?id=` y el paquete. |
| NFN-09 | `catalogo::tests::la_busqueda_y_el_match_coinciden_con_la_tabla` | `buscar` y el `match` de `marca` devuelven lo mismo que la tabla, y nada para identificadores ajenos. |
| NFN-09 | `catalogo::tests::aplica_la_gramatica_de_identificadores_android` | La gramática acepta identificadores válidos y rechaza segmentos vacíos, iniciales no alfabéticas y caracteres fuera de ASCII. |

Las pruebas de propiedades usan un generador congruencial propio y no añaden dependencias. Un fallo se reproduce con la misma semilla. [ADR 0007](adr/0007-endurecimiento-del-motor.md) · [lib.rs](../native/src/lib.rs) · [catalogo.rs](../native/src/catalogo.rs)

## Pruebas JVM

Se ejecutan en el equipo, sin dispositivo ni emulador. Gradle compila antes el motor Rust en `preBuild`, así que requieren la misma cadena de Rust que el ensamblado. [Guía del motor](motor.md)

```sh
./gradlew :app:testDebugUnitTest
```

El informe HTML queda en `app/build/reports/tests/testDebugUnitTest/` y los resultados XML en `app/build/test-results/testDebugUnitTest/`. Cada prueba de reglas lleva como prefijo el requisito que verifica.

| Requisitos | Prueba | Qué comprueba |
| --- | --- | --- |
| FN-01 | `ReglasTest.fn01_unoEsActivoYRequiereRevisionEnOpcionesDeDesarrollador` | Un valor `1` se marca «Revisar» y abre Opciones de desarrollador. |
| FN-01 | `ReglasTest.fn01_ceroFiableEsCorrectoYSinAccion` | Un `0` fiable es correcto y no ofrece acción. |
| FN-01 | `ReglasTest.fn01_ceroEnmascaradoAusenteOImprevistoQuedaSinVerificar` | Un cero no fiable, un valor ausente y valores imprevistos quedan «Sin verificar» con acceso a Opciones de desarrollador. |
| FN-01 | `ReglasTest.fn01_elCeroDejaDeSerFiableDesdeLaApi37` | El cero es fiable de API 26 a 36 y deja de serlo desde API 37. |
| FN-02 | `ReglasTest.fn02_antesDeAndroid11SeExplicaElRequisitoDeVersion` | En Android 8–10 se explica el requisito de versión, sin acción. |
| FN-03 | `ReglasTest.fn03_servicioDelCatalogoEsInformativoYElAjenoPideRevision` | Un servicio del catálogo es informativo, uno ajeno pide revisión y ambos muestran el componente y abren Accesibilidad. |
| FN-03 | `ReglasTest.fn03_unServicioDeControlRemotoPideRevision` | Un servicio con marca de control remoto pide revisión. |
| FN-03 | `ReglasTest.fn03_sinCatalogoElServicioQuedaSinVerificar` | Sin marca del motor, el servicio queda «Sin verificar» y abre Accesibilidad. |
| FN-04 | `ReglasTest.fn04_administradorMuestraComponenteYAbreSeguridad` | Cada administrador muestra su componente y abre Seguridad. |
| FN-05 | `ReglasTest.fn05_soloLaMarcaDeControlRemotoCuenta` | El bit de control remoto identifica la herramienta, también combinado con otra marca. La marca de accesibilidad sola no cuenta. |
| FN-05 | `ReglasTest.fn05_controlRemotoAbreLaFichaDeLaApp` | El hallazgo abre la ficha del paquete. |
| FN-06 | `ReglasTest.fn06_googlePlayQuedaFueraDeLosHallazgos` | El instalador Google Play no produce hallazgo. |
| FN-06 | `ReglasTest.fn06_otraTiendaSeIdentificaPorNombre` | Otro instalador figura por nombre y pide revisión. |
| FN-06 | `ReglasTest.fn06_instaladorAusenteQuedaSinVerificar` | Un instalador ausente o vacío queda «Sin verificar». |
| FN-06 | `ReglasTest.fn06_sinHallazgosIndicaCuantasAppsSeConsultaron` | El estado vacío indica cuántas apps se consultaron. |
| FN-08 | `ReglasTest.fn08_elPieAbreElPermisoDeInstalacionDesconocida` | El destino del pie es el permiso de instalación de apps desconocidas, sin paquete asociado. |
| FN-09 | `ReglasTest.fn09_opcionesDeDesarrolladorSiguenLaReglaDelCero` | Un `1` pide revisión y abre Opciones de desarrollador. Un `0` fiable es correcto. Un cero no fiable o un valor ausente quedan «Sin verificar». |
| FN-10 | `ReglasTest.fn10_sinBloqueoDePantallaPideRevisionEnSeguridad` | Con bloqueo es correcto y sin acción. Sin bloqueo pide revisión y abre Seguridad. Una lectura fallida queda «Sin verificar» con el título de la comprobación. |
| FN-11 | `ReglasTest.fn11_interpretaLaListaDeComponentesHabilitados` | La lista separada por `:` acepta la forma `paquete/.Clase`, descarta entradas mal formadas y elimina duplicados. Un valor ausente o vacío es una lista vacía. |
| FN-11 | `ReglasTest.fn11_clasificaLosOyentesDeNotificaciones` | Un oyente de control remoto y uno ajeno piden revisión. Uno del sistema es informativo. Todos muestran el componente y abren Acceso a notificaciones. |
| FN-12 | `ReglasTest.fn12_unaVpnActivaPideRevision` | Sin VPN es correcto. Con VPN pide revisión y abre VPN. Una lectura fallida queda «Sin verificar» con acceso a VPN. |
| NFN-05 | `ReglasTest.nfn05_lecturaIncompletaQuedaSinVerificarConAcceso` | Una lectura fallida deja la sección «Sin verificar» con acceso a Ajustes. |
| FN-07 | `ReglasTest.fn07_todoPendienteOSinVerificarTieneDestino` | Todo hallazgo «Revisar» o «Sin verificar» tiene un destino de Ajustes. |
| NFN-07 | `ReglasTest.nfn07_elResumenCuentaPendientesYSinVerificar` | La cabecera cuenta pendientes y sin verificar en todas las secciones. |
| NFN-04, NFN-07 | `ReglasTest.nfn04_etiquetaQuitaControlesBidiYConservaLetras` | Se quitan los doce controles bidireccionales, se conservan las letras, se usa la primera línea y el paquete si la etiqueta queda vacía. |
| NFN-04 | `ReglasTest.nfn04_etiquetaLargaSeRecortaSinPartirUnSurrogado` | La etiqueta se recorta a 100 caracteres sin partir un par sustituto. |
| NFN-04 | `ReglasTest.nfn04_cadaBotonNombraSuDestino` | El botón de cada destino nombra la pantalla de Ajustes que abre. Un destino sin nombre propio usa «Abrir Ajustes». |
| NFN-03 | `LoteTest.nfn03_separaLosIdentificadoresConUnByteCero` | El lote se codifica en UTF-8 con un byte cero entre identificadores. |
| NFN-03 | `LoteTest.nfn03_rechazaUnIdentificadorQueContieneElSeparador` | Un identificador con un byte cero se rechaza antes de cruzar JNI. |
| NFN-03 | `LoteTest.nfn03_exigeUnaMarcaPorPaquete` | Una respuesta con otra cardinalidad es un error. |
| NFN-03 | `LoteTest.nfn03_conservaElOrdenYAceptaLasMarcasDelContrato` | Las marcas conservan el orden. |
| NFN-03 | `LoteTest.nfn03_rechazaBitsFueraDelContratoLeidosSinSigno` | Un byte con bits fuera del contrato se rechaza. |
| FN-03, FN-05, NFN-03 | `LoteTest.nfn03_asociaCadaPaqueteConLaMarcaDeSuPosicion` | Cada paquete recibe la marca de su misma posición. |

Estas pruebas no cargan la biblioteca nativa ni consultan Android. [Reglas](../app/src/main/java/pe/qapaq/qhawak/Reglas.kt) · [Pruebas de reglas](../app/src/test/java/pe/qapaq/qhawak/ReglasTest.kt) · [Pruebas del lote](../app/src/test/java/pe/qapaq/qhawak/LoteTest.kt)

## Pruebas instrumentadas

En un dispositivo de pruebas o un emulador desbloqueado, ejecuta la tarea desde la raíz. En Windows usa `gradlew.bat` y en Linux o macOS usa `./gradlew`.

```sh
./gradlew :app:connectedDebugAndroidTest
```

Gradle guarda el informe HTML bajo `app/build/reports/androidTests/connected/` y los resultados XML bajo `app/build/outputs/androidTest-results/connected/`. [Guía de pruebas de Android](https://developer.android.com/studio/test/command-line?hl=es-419)

## Cobertura automatizada

| Requisitos | Prueba | Qué comprueba |
| --- | --- | --- |
| FN-01 a FN-07, FN-09 a FN-12 | `consultaElPerfilYAsociaLosPendientesConAjustes` | Consulta el perfil actual y valida las ocho secciones en orden y los tres elementos de Depuración. Contrasta el bloqueo de pantalla con una segunda lectura de `KeyguardManager` y exige una lectura concluyente de VPN. Comprueba los destinos de los pendientes y el instalador de la propia APK. |
| FN-03, FN-05, NFN-03 | `cargaLaBibliotecaNativaYConservaElOrdenDelLote` | Carga la biblioteca en Android y compara las marcas de un lote con coincidencias, nombres desconocidos y un duplicado. Usa las constantes de Kotlin como valores esperados, de modo que también verifica que coinciden con las de Rust. Comprueba el lote vacío y la asociación por paquete único. [ADR 0005](adr/0005-contrato-de-marcas.md) |
| FN-07 | `dirigeLaNavegacionSoloAComponentesExplicitosDeAjustes` | Resuelve una actividad del sistema, descarta el paquete de la aplicación y comprueba la URI cuando hay una ficha específica. |
| NFN-04, NFN-07 | `conservaLasLetrasOriginalesYQuitaLosControlesDeDireccion` | Comprueba texto con escritura de derecha a izquierda, controles bidireccionales, saltos de línea y el identificador usado cuando la etiqueta queda vacía. |
| NFN-06 | `abreDesdeElLanzadorYPresentaLaRevision` | Abre la actividad principal y busca su cabecera visible. |
| FN-01 a FN-06, FN-09 a FN-12, NFN-05, NFN-06 | `laActividadPublicaUnaRevisionCompleta` | Abre la actividad y espera hasta 20 segundos a que la cabecera muestre «Última revisión», es decir, a que el informe se publique en el hilo principal. |
| NFN-02, NFN-05 | `unaRevisionCanceladaLiberaElHiloDeConsulta` | Ejecuta el inspector en un hilo ya interrumpido y comprueba que termina por cancelación antes de consultar el perfil. |

## Flujo de integración

El flujo se ejecuta en cada envío y solicitud de cambios. Las capas van de la más barata a la más costosa y cada una detiene el flujo si falla.

1. Formato y lints Rust: `cargo fmt --check`, y `cargo clippy -D warnings` en el anfitrión y para `aarch64-linux-android`.
2. Pruebas Rust: `cargo test --locked`, con la cadena fijada en `rust-toolchain.toml`.
3. Pruebas JVM, lint y ensamblado: `:app:testDebugUnitTest :app:lintDebug :app:assembleDebug :app:assembleDebugAndroidTest :app:assembleRelease`. La variante de publicación se minifica con R8 y queda sin firmar.
4. Comprobación de la APK: firma de depuración con `apksigner`. En las dos variantes, `aapt2` confirma la ausencia de `android.permission.INTERNET` (NFN-01), que `ACCESS_NETWORK_STATE` no altera, y el SDK mínimo 26, y se comprueba `libqhawak.so` en las cuatro ABI (NFN-06). Se publica la suma SHA-256 de la APK de depuración.
5. Instrumentación en un emulador x86_64 con API 35.

| Artefacto | Contenido | Se guarda |
| --- | --- | --- |
| `informes-verificacion` | Informes de pruebas JVM y de lint (`app/build/reports/`, `app/build/test-results/`) | Siempre, aunque falle un paso anterior |
| `qapaq-qhawak-android` | APK de depuración y `SHA256SUMS` | Si la APK pasa la comprobación |
| `informes-instrumentados` | Informe HTML y resultados XML de la instrumentación | Siempre, aunque falle un paso anterior |

El informe de lint queda dentro de `app/build/reports/` como `lint-results-debug.html`. Para asociar un resultado con una APK, comprueba la revisión Git de la ejecución, el resultado del paso **Probar en Android 35** y la suma del artefacto. [Flujo de integración](../.github/workflows/android.yml) · [Pruebas instrumentadas](../app/src/androidTest/java/pe/qapaq/qhawak/RevisionInstrumentadaTest.kt) · [Pruebas de catálogo](../native/src/catalogo.rs)

La matriz siguiente cubre lo que requiere una configuración controlada o un dispositivo real, como contrastar interruptores con Ajustes, navegar con TalkBack y verificar las pantallas de distintos fabricantes. Los tiempos de revisión y desplazamiento se miden en el teléfono. [Criterios FN y NFN](requisitos.md)

## Matriz de aceptación manual

Usa un teléfono de pruebas con el que puedas cambiar las opciones y anota fabricante, modelo, API, ABI y revisión Git. Registra para cada fila el valor observado en Ajustes, el texto del informe y el resultado. Estos casos son un protocolo reproducible para la validación pendiente en cada modelo.

| Caso | Preparación y acción | Criterio de aceptación |
| --- | --- | --- |
| USB | Compara el interruptor activado y desactivado. Vuelve desde Opciones de desarrollador tras cada cambio. | En API 26–36, rojo al leer uno y verde al leer cero. En API 37+, una lectura cero queda sin verificar. La revisión se actualiza al regresar. |
| Depuración inalámbrica | En API 30+, conéctate a una red Wi-Fi de pruebas y conmuta la opción en Ajustes. Repite en un emulador API 26–29. | Si el ajuste es legible, el valor y el texto coinciden con Ajustes. En un sistema que omite el valor aparece «Sin verificar». En API 26–29 se explica la versión requerida. |
| Accesibilidad | Activa un servicio conocido del catálogo, por ejemplo TalkBack. Contrasta con un servicio de prueba propio cuyo paquete esté fuera del catálogo. | Aparecen los componentes habilitados. El conocido se identifica como informativo. El otro pide revisión y abre Accesibilidad. Al deshabilitarlo desaparece tras volver. |
| Administración | En un dispositivo de laboratorio con un administrador ya configurado, contrasta sus componentes con Seguridad. Repite con un perfil sin administradores. | La lista refleja el perfil en uso, cada entrada abre Seguridad y el estado vacío se describe de forma explícita. |
| Control remoto | Compara un perfil vacío con otro que tenga una app del catálogo, por ejemplo AnyDesk. Abre sus detalles desde el informe. | Aparece el identificador exacto en el segundo perfil y se abre la ficha de esa app. Una etiqueta visual similar por sí sola carece de efecto. |
| Opciones de desarrollador | Activa y desactiva Opciones de desarrollador con su interruptor superior. Repite en cada API disponible, al menos una entre 26 y 36 y otra 37 o superior. | El primer elemento de Depuración coincide con Ajustes. Con API 37+ un cero queda sin verificar. Si con API < 37 el informe muestra «Correcto» con las opciones activas, registra modelo y API: es el riesgo descrito en el [ADR 0008](adr/0008-nuevas-comprobaciones.md#consecuencias). |
| Bloqueo de pantalla | Compara el teléfono sin bloqueo o con deslizamiento y con un PIN de pruebas. Vuelve desde Seguridad tras cada cambio. | Sin bloqueo pide revisión y abre Seguridad. Con PIN es correcto y sin acción. |
| Acceso a notificaciones | Concede el acceso a una app de prueba propia y, si está disponible, a una app del catálogo de control remoto. Retíralo después. | Aparecen los componentes concedidos. Ambos piden revisión y abren Acceso a notificaciones. Los del sistema son informativos. Al retirar el acceso desaparece tras volver. |
| VPN | Conecta una VPN de prueba y desconéctala. Repite con Wi-Fi y con datos móviles si el equipo los tiene. | Conectada, la sección pide revisión y abre VPN. Desconectada, es correcta. Anota si el fabricante abre otra pantalla. |
| Instalador | Contrasta una app instalada por Play, otra instalada por una tienda diferente y una con instalador ausente. Usa la propia APK de pruebas cuando proceda. | La de Play queda fuera de los pendientes de origen. El instalador distinto figura por nombre. La fuente ausente queda sin verificar. Cada hallazgo abre la ficha correcta. |
| Navegación y preferencias | Toca el acceso a instalaciones desconocidas y selecciona el navegador o gestor de archivos utilizado. Comprueba también la navegación de un fabricante que omita algún destino. | El usuario puede revocar el permiso del instalador en Ajustes. Ante un destino indisponible se abre Ajustes generales o se indica la ruta manual. |
| Ciclo de vida y accesibilidad | Gira el teléfono durante una revisión, cambia de aplicación, regresa y pulsa «Volver a revisar». Aumenta el tamaño del texto y recorre las tarjetas con TalkBack. | La revisión vigente finaliza y los botones corresponden al hallazgo visible. Los estados tienen texto distinguible con el lector de pantalla y al prescindir del color. |

Para probar USB desconectado sin perder el informe al desactivar ADB, abre la aplicación desde el lanzador del propio teléfono. Al terminar, devuelve cada ajuste a su valor anterior. Para registrar resultados utiliza datos ficticios o una descripción anonimizada del perfil.

## Alertas, cobertura y reporte (FN-13 a FN-15)

- JVM: `RevisionYReporteTest` contrasta los cinco motivos de app, inventario no disponible, cotejo incompleto, estados no reportables y filtrado de los campos que salen de la app. Valida el texto exacto y el rechazo de identificadores malformados.
- Android: `RevisionInstrumentadaTest` verifica los contadores frente al inventario real del perfil, el resultado publicado en pantalla y el flujo de vista previa. Un monitor intercepta el selector: cancelar no lo abre y confirmar sí. Otra prueba inspecciona el intent de texto y descarta destinatario y adjuntos. No se comparte nada con una app externa durante estas pruebas.
- CI: `version-fuente.txt` permite cotejar la versión incluida en los recursos de las APK de depuración y publicación. Sigue vigente la comprobación de ausencia del permiso de Internet.

### Piloto manual (perfil de prueba, sin datos reales)

1. Activa el modo avión y abre Qhawak. Comprueba los recuentos, la advertencia de alcance y que la revisión sigue funcionando. Repite con un perfil de trabajo si el equipo lo permite; no se combina el inventario de perfiles distintos.
2. Usa una app de prueba instalada desde una fuente autorizada fuera de Google Play. Revisa la razón, el siguiente paso y la advertencia de que el hallazgo no confirma malware. Verifica que la acción de Ajustes no modifica por sí sola el dispositivo.
3. Abre «Previsualizar reporte» desde la fila. Comprueba que solo identifica el paquete elegido, el motivo y la versión del catálogo. Cancela y verifica que no aparece el selector. Vuelve a abrirlo y confirma: solo entonces aparece el selector de Android. Para un envío de demostración, usa un destino de pruebas autorizado y datos sintéticos.
4. Con TalkBack y fuente ampliada, verifica la lectura del alcance, las acciones identificadas por fila y la vista previa desplazable. Repite con una política administrada que bloquee compartir entre perfiles. Registra el nivel de API, el modelo y el resultado; el CI no sustituye estas comprobaciones.
