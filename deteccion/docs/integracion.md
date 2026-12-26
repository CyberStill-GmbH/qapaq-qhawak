# Integración

Plan para unir este motor con la app. **Nada de esto está hecho**: aquí solo se escribe en `deteccion/`.

Referencias del 2026-12-26: [PR 1](https://github.com/CyberStill-GmbH/qapaq-qhawak/pull/1), `cursor/fase-2-base-android-7999` en `01587f0`, y [PR 3](https://github.com/CyberStill-GmbH/qapaq-qhawak/pull/3), `cursor/p05-inicio-7999` en `2b6a0ec`, que se apoya en el 1. Si cambian, hay que repasar las rutas.

## Orden

1. Fusionar el PR 1, después el PR 3 y después `claude/motor-deteccion`. El único conflicto es `app/build.gradle.kts`: **vale la eliminación del PR 1**.
2. Crear una rama de integración aparte. `AGENTS.md` prohíbe hoy tocar `deteccion/` y abrir P11, así que antes hay que cambiar esa regla con aprobación.
3. Hacer los cinco pasos de abajo, uno por confirmación. Cada uno deja la app compilando y se puede revertir solo.

## Paso 1 · Enlazar los crates

Los crates **no se mueven**. Se quedan en `deteccion/nucleo-rust` con su propio workspace y su CI, y `nucleo/` depende de ellos por ruta.

| Crate | Destino |
| --- | --- |
| `motor` | Dependencia nueva de `puente-ffi`. Es la única entrada para abrir reglas |
| `deteccion-aplicacion`, `deteccion-dominio` | Dependencias de `puente-ffi`, con el alias `deteccion` y `deteccion_dominio` para no confundirlos con los de `nucleo/` |
| `reglas`, `firmas` | Llegan a través de `motor`, sin la función `compilador` |
| `cli`, `fuzz` | Se quedan. No llegan a la app |

| Archivo | Cambio |
| --- | --- |
| `nucleo/crates/puente-ffi/Cargo.toml` | Las tres dependencias anteriores, con `path = "../../../deteccion/nucleo-rust/crates/…"` |
| `nucleo/Cargo.lock` | Regenerarlo |
| `android/core/puente-nucleo/motor.gradle.kts` | Añadir `deteccion/nucleo-rust/crates/**`, su `Cargo.toml` y el paquete de reglas a `inputs` de `compilarMotor` y `generarUniffi`. Sin eso, un cambio en las reglas no recompila la biblioteca |
| `.github/workflows/android.yml` | `cargo audit` solo mira `nucleo/Cargo.lock`, que ya incluirá las dependencias nuevas. Exige Rust 1.89 o posterior |

**Paquete incluido.** Lo genera `qhawak-lab empaquetar`. El archivo y su huella se confirman juntos en `nucleo/crates/puente-ffi/reglas/`, y se leen con `include_bytes!` y una constante. El CI debe volver a generarlo y comprobar que es idéntico, para que nadie lo cambie a mano.

*Comprobado en una copia:* con el nombre corto, Cargo se niega por paquetes repetidos. Con `deteccion-*`, `cargo check -p puente-ffi` termina bien en el equipo de desarrollo. `motor` pasa `cargo check` para las cuatro arquitecturas de la app, también solo en ese equipo: el CI de este motor cubre arm64. Falta generar y ejecutar la biblioteca.

## Paso 2 · Cambiar el recolector

| Archivo | Cambio |
| --- | --- |
| `settings.gradle.kts` | Incluir `:deteccion:nucleo` y `:deteccion:android`, con `projectDir` en `deteccion/recolector-android/`. No incluir `laboratorio` ni `app-sintetica` |
| `deteccion/recolector-android/android/build.gradle.kts` | `api(project(":nucleo"))` es una ruta absoluta y fallará. Cambiarla para que valga en las dos compilaciones |
| `gradle/libs.versions.toml` | Añadir el alias `kotlin-jvm`, que usa `nucleo` |
| `gradle/verification-metadata.xml` | Añadir las sumas del complemento `kotlin-jvm` |
| `android/adaptadores/sistema-android/build.gradle.kts` | Depender de `:deteccion:android` |
| `android/app/src/main/AndroidManifest.xml` | Añadir `ACCESS_NETWORK_STATE`. `QUERY_ALL_PACKAGES` ya está. Ninguno da acceso a Internet |
| `…/adaptadores/sistema/RecolectorObservacion.kt` | Se sustituye por un adaptador pequeño que llama a `recolectorAndroid(contexto)` en `Dispatchers.IO`, pasa la cancelación de la corrutina y entrega cada observación en JSON |
| `…/adaptadores/sistema/AjustesSistema.kt` | Se queda |
| `InicioFactory.kt`, `MainActivity.kt`, `RevisionInstrumentadaTest.kt` | Dejan de usar `ObservacionPuente` |

**Por qué sustituirlo.** El actual lee la accesibilidad solo de `AccessibilityManager`, así que en Android 8 a 13 no ve los servicios que no declaran su tipo de respuesta. Además convierte los fallos de lectura en listas vacías y toma solo el primer firmante.

Al usarlo:

- Pasar `Resumen.inventario` como inventario. Con `solo`, siempre es `null`.
- Mostrar `pendientes` como no revisadas, y avisar si `sinDescribir` no es cero. `sinFicha` casi siempre cuenta alguna biblioteca: no es una alarma, pero tampoco se revisaron.
- Anotar en disco cuándo empieza y termina una revisión. Si el proceso murió a mitad, repetirla con `etiquetas = false`.
- Permitir cancelar siempre. El límite de tiempo no cubre la lista de apps.
- No activar `android:hasFragileUserData`: conservaría la línea base al desinstalar.

## Paso 3 · Adaptar el puerto

`MotorDeteccion` no sirve tal cual:

| Hoy | Problema | Cambio |
| --- | --- | --- |
| Recibe `ObservacionDispositivo` | Le faltan señales de tres estados, iniciador, todos los certificados e inventario | Recibir una solicitud con las observaciones JSON, el inventario y la fecha |
| `&self`, sin almacén | El motor guarda la línea base | `&mut self`, o que el adaptador tenga el almacén |
| Devuelve `Vec<Hallazgo>` | Se pierden lo no comprobado, lo excluido, la guía y las detecciones sin activar | Devolver un resultado que conserve el informe completo |
| `validar()` rechaza toda la revisión por un nombre raro | Una sola app podría impedir la revisión | Rechazar solo esa app y mostrarla como no comprobada |
| Hasta 4000 apps | Aquí el máximo es 2000 | Decidir uno. Por encima, error y no un resultado parcial |

| Archivo | Cambio |
| --- | --- |
| `nucleo/crates/aplicacion/src/motor.rs` | El puerto nuevo. `MotorDeteccionActual` se queda hasta el paso 5 |
| `nucleo/crates/aplicacion/src/lib.rs` | `ejecutar_revision_con` ya permite elegir motor. `ejecutar_revision` deja de fijar el actual |
| `nucleo/crates/puente-ffi/src/lib.rs` | El adaptador `MotorQhawak`: abre las reglas con `motor::abrir`, lee cada observación con `contrato::leer_observacion_app`, llama a `revisar` y traduce. Contiene los pánicos con `catch_unwind` y no permite dos revisiones a la vez |
| `nucleo/crates/puente-ffi/src/conversion.rs` | La traducción de la tabla siguiente |
| `nucleo/crates/puente-ffi/src/lib.rs`, funciones nuevas | `aceptar_cambios`, `borrar_datos` y los casos de respuesta: `actualizar_casos` después de **cada** revisión, `abrir_caso`, `avanzar_caso`, `retomar_caso` y `borrar_caso`. Siempre de uno en uno: dos a la vez se pisan |
| `android/core/puente-nucleo/…/PuenteNucleo.kt` y `ModelosPuente.kt` | Los tipos nuevos, y `AlmacenLineaBase` sobre `almacenLineaBaseAndroid(contexto)`. Un `null` es `NoCreada`; una `IOException`, error de lectura o escritura |

**No existen todavía en Android** los almacenes del paquete, de su marca y de los casos. `AlmacenEnArchivo` sirve de base, con un archivo para cada uno. El del paquete puede esperar mientras no haya clave de producción: basta uno que siempre responda que no hay ninguno.

`aceptar_cambios` recibe el `InformeApp` que la persona vio. La frontera debe conservarlo en memoria mientras se muestre, porque el JSON no lo incluye.

## Paso 4 · Traducir los hallazgos

| `Hallazgo` de la app | Sale de |
| --- | --- |
| `id` | `regla:paquete`, como `TRO-01:com.ejemplo`. Las pruebas de hoy esperan otros prefijos |
| `tipo` | `App`. El motor no tiene todavía reglas de configuración |
| `estado` | `PorRevisar` si hay hallazgo; `Informativo` para ACC-01; `NoComprobable` para cada regla sin comprobar. **Nunca `Correcto`** |
| `gravedad` | `critica` y `alta` → `Alta`; `media` y `baja` → `Media`; `informativa` → `Informativa` |
| `titulo`, `detalle` | `titulo` y `explicacion`, como texto plano |
| `paquete`, `nombre_app` | Paquete, y etiqueta saneada |
| `abre_alerta_espia` | Verdadero **solo** si la clasificación es `software_espia` |

Se pierde la diferencia entre crítica y alta. Es mejor añadir `Critica` al tipo de la app y cambiar `InicioEstado.kt`, que hoy solo cuenta `alta` como urgente.

**Sin sitio en la interfaz actual:** `aviso`, `guia_pasos`, `causas`, `sin_comprobar`, `reglas_excluidas`, `detecciones_sin_activar`, `cambios`, `paquete`, `linea_base` y los casos de respuesta. Ninguna pantalla muestra todavía un hallazgo suelto y P11 no existe. **Hasta tener al menos los pasos de la guía, lo no comprobado y P11, no conviene publicar.**

`RevisionTipada.kt` separa los campos con `|`. Una etiqueta que lo contenga desplaza las columnas y puede perder `abreAlertaEspia`. Hay que cambiarlo por JSON antes de guardar nombres de apps.

## Paso 5 · Retirar lo que sobra

Solo cuando los pasos anteriores estén en uso y sus pruebas pasen.

| Código | Se retira |
| --- | --- |
| `RecolectorObservacion.kt` | Al acabar el paso 2 |
| `ObservacionPuente`, `AppPuente`, `ServicioPuente`, `AdminPuente`, `LecturaPuente` en `ModelosPuente.kt`, y sus equivalentes `*Ffi` | Al acabar el paso 3 |
| `MotorDeteccionActual` | Cuando cada regla de la tabla de equivalencia tenga sustituta |
| `depuracion`, `accesibilidad`, `administradores`, `control_remoto` y `origen` en `nucleo/crates/dominio/src/lib.rs`, y `catalogo.rs` | Una a una, con su prueba |

Mientras falten reglas de configuración, **los dos motores funcionan a la vez** y la app une sus resultados. Quitar el actual antes dejaría de avisar de la depuración USB, el bloqueo y los accesos sueltos.

### Equivalencia

| Regla de la app | En este motor | Falta |
| --- | --- | --- |
| Depuración, opciones de desarrollador y bloqueo | Señales `dispositivo.*`, sin regla | Aprobar reglas de configuración |
| Servicio de accesibilidad | ESP-02, TRO-01, TRO-02, ACC-01 y ACC-02 usan `accesibilidad.activo`, siempre con otro acceso | Decidir si se sigue avisando del servicio solo |
| Administrador | ESP-02 y ACC-02, con otros accesos | Lo mismo |
| Control remoto | ESP-04 reconoce familias de supervisión, que son otra fuente | Llevar su catálogo aquí o conservarlo |
| Origen | `app.origen_play` y `app.instalador_fuera_de_play`. Mira también el iniciador, así que un APK que dice venir de Play **da otro resultado** | Decidir si se avisa del origen solo. Aquí nunca basta |

## Pruebas

| Dónde | Qué |
| --- | --- |
| `nucleo/crates/puente-ffi` | Cada fila de la traducción. Que solo `software_espia` abre P11. Que lo no comprobado nunca sale como `Correcto` |
| `nucleo/crates/puente-ffi` | Que el paquete incluido coincide con su huella, es de publicación y se rechaza otro |
| `RevisionInstrumentadaTest.kt` | Cambiar los prefijos esperados. Una revisión real en emulador, de principio a fin |
| `InicioEstadoTest.kt`, `InicioCapturaTest.kt` | Un hallazgo crítico cuenta como urgente. Capturas nuevas |
| `RevisionTipada` | Etiquetas con `\|`, saltos de línea y caracteres raros |
| Manual | Cancelar, girar la pantalla, matar el proceso a mitad y volver a abrir |

## Revertir

- Cada paso es una confirmación. `git revert` del último devuelve el estado anterior sin tocar los demás.
- Hasta el paso 5, volver al motor actual es cambiar una línea: el motor que recibe `ejecutar_revision_con`.
- Al volver atrás quedan archivos en `noBackupFilesDir`. Los hallazgos guardados con el formato nuevo no los entiende la versión antigua: debe tratarlos como «sin revisión» y no fallar.
- Android no permite instalar una versión menor. Revertir en producción es publicar otra mayor con el código anterior.

## Qué debe enviar el recolector

- **`app.app_del_sistema` y `app.gestionada_por_mdm`** descartan ESP-02, TRO-01, TRO-02, ACC-01 y ACC-02. Deben salir de Android, nunca del nombre del paquete. Si no se pueden leer, `no_comprobable`. El recolector nunca afirma la segunda: **en un teléfono administrado por la empresa, esas reglas también avisan de sus apps**, con el dato en el `sin_comprobar` del hallazgo. La interfaz debe decir que no se pudo comprobar si la gestiona la empresa. Para excluirlas, ver la [propuesta](decisiones/0008-apps-de-la-empresa.md).
- **`iniciador`** y sus certificados, desde API 30. En versiones anteriores, `no_comprobable` con `version_android`.
- **Los certificados en SHA-1 y SHA-256.** El SHA-1 solo sirve para comparar con la fuente pública.
- **`<queries>`** o el permiso equivalente para ver Google Play y las tiendas. Si no se ven, Android devuelve un iniciador nulo. Incluir también `com.android.shell`, para reconocer las instalaciones por ADB.
- **`app.iniciador_del_sistema`**, necesario para confirmar Google Play y las tiendas.
- **`superposicion.declarado`** es lo que usan las reglas. `concedido` solo se puede leer desde Android 11.

## Qué debe cumplir la interfaz

- Si `paquete.vigencia` no es `vigente`, `guardado_descartado` o `marca_sin_comprobar` son verdaderos o hay `version_perdida`, decirlo sin alarma: la revisión sigue valiendo.
- **P11 se abre solo** con un hallazgo de clasificación `software_espia`. Ninguna otra la abre.
- Mostrar `detecciones_sin_activar` junto al resultado: «Esta versión todavía no busca…». No es un error ni un pendiente de la persona.
- En los casos de respuesta, ofrecer siempre «necesito ayuda», usar `FLAG_SECURE` y no mostrar avisos visibles. Si están dañados, decirlo y ofrecer borrarlos.
- Mostrar títulos y explicaciones como texto plano, nunca como HTML.
- Presentar DOB-01, ESP-07 y ESP-08 como una pregunta, sin colores ni palabras de alarma.
- Mostrar `guia_pasos` en su orden, sin reescribirlos.
- Si `incompleta` es verdadero, decirlo junto al resultado y nombrar qué faltó, aunque haya hallazgos.
- Mostrar ACC-01 y todo lo de gravedad `informativa` sin colores ni sonidos de alarma.
- Mostrar en los créditos el texto de `Indicadores::atribucion()`. Lo exige la licencia CC BY 4.0.
- No mostrar nunca `sin_coincidencias` como «seguro». Mostrar `aviso`.
- Mostrar `cambios` y `cambios_sin_comprobar` antes de ofrecer aceptarlos, y las `reglas_excluidas` como descartadas, no como ausencia de señales.
- Si `guia` es más prudente que la de los hallazgos, presentarla como precaución y no como alerta.
- Mostrar `sin_reglas` como «no se comprobó».
- Mostrar `reglas_sin_comprobar` y las observaciones rechazadas como no comprobadas.
- Sanear la etiqueta de las apps antes de mostrarla.

## Cambios en documentos del repositorio

| Documento | Cambio |
| --- | --- |
| `AGENTS.md` y ADR 0012 | Permitir la rama de integración y abrir P11 con la regla aprobada |
| ADR 0001 y ADR 0009 | [0001 · Línea base persistente](decisiones/0001-linea-base-persistente.md) reemplaza en parte la conservación solo en memoria. Además exigen otra versión de la app para actualizar el catálogo: recibir un [paquete firmado](decisiones/0009-paquetes-firmados.md) necesita su propia decisión |
| `docs/requisitos.md`, NFN-01, y ADR 0011 | Admitir la línea base privada y los casos de respuesta, y comprobar que se excluyen de las copias |
| ADR 0003 | Las reglas ya pasaron a Rust en el PR 1. Falta decir cuál de los dos motores manda |
| ADR 0007 | Declara Rust 1.85 y este motor exige 1.89 |
| ADR 0008 | Descartó la lista externa de stalkerware, que el motor ya usa. La superposición concedida sí se puede leer desde Android 11. Ver [límites](limites-de-android.md) |
| ADR 0010 | Añadir el destino de los crates y de los módulos del recolector |
| `README.md`, Privacidad | Decir que hay una línea base privada y casos de respuesta en el teléfono |
| Manifiesto | La línea base no necesita reglas propias: `noBackupFilesDir` se excluye siempre |

## CI de Android

`Verificación Android` no tiene filtro de rutas y se ejecuta también con los cambios de este motor. En `claude/motor-deteccion` se corrigió Java 17 en `app/build.gradle.kts`, con permiso expreso. Es el único cambio fuera de `deteccion/` y desaparece al fusionar el PR 1.

## Comparación con el backend

El servicio de `dotcita/qhawak-backend-ci` solo publica un catálogo por `GET`. No recibe observaciones ni informes y responde 405 a los demás métodos, así que no hay conflicto. Diferencias:

| Aspecto | Backend | Motor |
| --- | --- | --- |
| Versión | Campo `esquema`, valor 1 | Campo `contrato`, valor 1, y `formato` en el paquete |
| Revisión del contenido | SHA-256 de las entradas | `version` creciente, necesaria para impedir versiones anteriores |
| JSON canónico | Claves en orden alfabético | Campos en el orden de su definición |
| Nombre de paquete | Dos o más segmentos | Todo lo que Android instala, también nombres raros como `a..b`. En los catálogos, la forma habitual |
| Categorías | `accesibilidad`, `control_remoto` | Sin equivalente todavía. Las familias de supervisión de la fase B vienen de otra fuente y no las cubren |

`ReporteSeguridad.kt` comparte un paquete y un motivo de una lista cerrada. No admite los hallazgos nuevos y necesitará motivos propios.
