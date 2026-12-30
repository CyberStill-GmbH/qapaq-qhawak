# Integración

Plan para unir este motor con la app, **aprobado el 2026-12-26 y sin empezar**. No se ejecuta hasta que el responsable avise de que los PR 1 y 3 están en `main`.

Referencias del 2026-12-26: [PR 1](https://github.com/CyberStill-GmbH/qapaq-qhawak/pull/1), `cursor/fase-2-base-android-7999` en `01587f0`, y [PR 3](https://github.com/CyberStill-GmbH/qapaq-qhawak/pull/3), `cursor/p05-inicio-7999` en `2b6a0ec`, que se apoya en el 1. Si cambian, hay que repasar las rutas.

## Orden

1. Fusionar el PR 1, después el PR 3 y después `claude/motor-deteccion`. El único conflicto es `app/build.gradle.kts`: **vale la eliminación del PR 1**.
2. Crear una rama de integración aparte. `AGENTS.md` prohíbe hoy tocar `deteccion/` y abrir P11. Se cambia **dentro de ese PR** y solo para permitir las rutas necesarias.
3. Hacer los cinco pasos de abajo. Los pasos 3 y 4 van juntos. Cada confirmación deja la app compilando y se revierte sola.
4. **Antes de proponer el PR**, compilar la app integrada en sus dos variantes, `personal` y `gestionada`, y hacer el recorrido completo en emulador: revisar, ver el resultado, abrir un caso, abandonarlo, retomarlo y borrar los datos.

**Los dos motores conviven solo durante la transición, y en publicación nunca se muestran resultados de ambos.** Mientras tanto, la versión publicada usa el actual. Compararlos solo se permite en compilaciones de desarrollo. El PR final cambia al nuevo y retira el antiguo a la vez.

## Paso 1 · Enlazar los crates

Los crates **no se mueven**. Se quedan en `deteccion/nucleo-rust` con su propio workspace y su CI, y `nucleo/` depende de ellos por ruta.

| Crate | Destino |
| --- | --- |
| `motor` | Dependencia nueva de `puente-ffi`. Es la única entrada para abrir reglas |
| `deteccion-aplicacion`, `deteccion-dominio` | Dependencias de `puente-ffi`, con el alias `deteccion` y `deteccion_dominio` para no confundirlos con los de `nucleo/` |
| `reglas`, `firmas`, `correlacion` | Llegan a través de `motor`, sin la función `compilador` |
| `analisis-apk` | Todavía no. Cuando se conecte necesitará las rutas de `archivosDeApp` y lo que Android informa del manifiesto |
| `cli`, `fuzz` | Se quedan. No llegan a la app |

| Archivo | Cambio |
| --- | --- |
| `nucleo/crates/puente-ffi/Cargo.toml` | Las tres dependencias anteriores, con `path = "../../../deteccion/nucleo-rust/crates/…"` |
| `nucleo/Cargo.lock` | Regenerarlo |
| `android/core/puente-nucleo/motor.gradle.kts` | Añadir `deteccion/nucleo-rust/crates/**`, su `Cargo.toml` y el paquete de reglas a `inputs` de `compilarMotor` y `generarUniffi`. Sin eso, un cambio en las reglas no recompila la biblioteca |
| `.github/workflows/android.yml` | `cargo audit` solo mira `nucleo/Cargo.lock`, que ya incluirá las dependencias nuevas. Exige Rust 1.89 o posterior |

**Paquete incluido.** Lo genera `qhawak-lab empaquetar`. El archivo y su huella se confirman juntos en `nucleo/crates/puente-ffi/reglas/`, y se leen con `include_bytes!` y una constante. El CI debe volver a generarlo y comprobar que es idéntico, para que nadie lo cambie a mano.

*Comprobado en una copia:* con el nombre corto, Cargo se niega por paquetes repetidos. Con `deteccion-*`, `cargo check -p puente-ffi` termina bien en el equipo de desarrollo. `motor` pasa `cargo check` para las cuatro arquitecturas de la app, también solo en ese equipo: el CI de este motor cubre arm64. Falta generar y ejecutar la biblioteca.

## Paso 2 · Añadir el recolector

El nuevo entra **al lado** del actual, que se queda hasta el paso 5: `MotorDeteccionActual` solo entiende lo que ese recolector produce.

| Archivo | Cambio |
| --- | --- |
| `settings.gradle.kts` | Incluir `:deteccion:nucleo` y `:deteccion:android`, con `projectDir` en `deteccion/recolector-android/`. No incluir `laboratorio` ni `app-sintetica` |
| `deteccion/recolector-android/android/build.gradle.kts` | `api(project(":nucleo"))` es una ruta absoluta y fallará. Cambiarla para que valga en las dos compilaciones |
| `gradle/libs.versions.toml` | Añadir el alias `kotlin-jvm`, que usa `nucleo` |
| `gradle/verification-metadata.xml` | Añadir las sumas del complemento `kotlin-jvm` |
| `android/adaptadores/sistema-android/build.gradle.kts` | Depender de `:deteccion:android` |
| `android/app/src/main/AndroidManifest.xml` | Añadir `ACCESS_NETWORK_STATE`. `QUERY_ALL_PACKAGES` ya está. Ninguno da acceso a Internet |
| `…/adaptadores/sistema/RecolectorDeteccion.kt`, nuevo | Llama a `recolectorAndroid(contexto)` en `Dispatchers.IO`, pasa la cancelación de la corrutina y entrega cada observación en JSON |
| `…/adaptadores/sistema/RecolectorObservacion.kt` y `AjustesSistema.kt` | Sin cambios |

Al acabar, la app compila y se comporta igual. El recolector nuevo solo lo usan sus pruebas.

**Por qué sustituir el actual.** Hoy lee la accesibilidad solo de `AccessibilityManager`, así que en Android 8 a 13 no ve los servicios que no declaran su tipo de respuesta. Además convierte los fallos de lectura en listas vacías y toma solo el primer firmante.

Al usarlo:

- Pasar `Resumen.inventario` como inventario. Con `solo`, siempre es `null`.
- Mostrar `pendientes` como no revisadas, y avisar si `sinDescribir` no es cero. `sinFicha` casi siempre cuenta alguna biblioteca: no es una alarma, pero tampoco se revisaron.
- Anotar en disco cuándo empieza y termina una revisión. Si el proceso murió a mitad, repetirla con `etiquetas = false`.
- Si lanza `InventarioIlegible`, ya entregó el estado del teléfono, pero ninguna app: decir que no se pudieron revisar. Nunca mostrarlo como una revisión sin hallazgos.
- Permitir cancelar siempre. El límite de tiempo no cubre la lista de apps.
- No activar `android:hasFragileUserData`: conservaría la línea base al desinstalar.

## Paso 3 · Adaptar el puerto y conectar

`MotorDeteccion` no sirve tal cual:

| Hoy | Problema | Cambio |
| --- | --- | --- |
| Recibe `ObservacionDispositivo` | Le faltan señales de tres estados, iniciador, todos los certificados e inventario | `type Observacion`: cada motor declara la suya. La del nuevo lleva las observaciones JSON, el inventario y la fecha |
| `&self`, sin almacén | El motor guarda la línea base | `&mut self` |
| Devuelve `Vec<Hallazgo>` | Se pierden lo no comprobado, lo excluido, la guía y las detecciones sin activar | `type Resultado`: el nuevo conserva el informe completo |
| `validar()` rechaza toda la revisión por un nombre raro | Una sola app podría impedir la revisión | Rechazar solo esa app y mostrarla como no comprobada |
| Hasta 4000 apps | Aquí el máximo es 2000 | Decidir uno. Por encima, error y no un resultado parcial |

Con los dos tipos asociados, `MotorDeteccionActual` implementa el mismo puerto sin cambiar sus reglas.

| Archivo | Cambio |
| --- | --- |
| `nucleo/crates/aplicacion/src/motor.rs` | El puerto con sus dos tipos. `MotorDeteccionActual` los fija en los de hoy |
| `nucleo/crates/aplicacion/src/lib.rs` | `ejecutar_revision` no cambia. Una función nueva, `ejecutar_deteccion`, usa **solo** el motor nuevo. Nunca une ni guarda juntos los hallazgos de los dos |
| `nucleo/crates/puente-ffi/src/lib.rs` | El adaptador `MotorQhawak`: abre las reglas con `motor::abrir`, lee cada observación con `contrato::leer_observacion_app`, llama a `revisar` y traduce. Contiene los pánicos con `catch_unwind` y no permite dos revisiones a la vez |
| `nucleo/crates/puente-ffi/src/lib.rs`, funciones nuevas | `ejecutar_deteccion_ffi` junto a `ejecutar_revision_ffi`; `aceptar_cambios`, `borrar_datos` y los casos de respuesta: `actualizar_casos` una vez después de **cada** revisión, con el plazo que apruebe Seguridad, `abrir_caso`, `caso_sin_guardar`, `guardar_evidencia`, `avanzar_caso`, `avanzar_grupo`, `plan_de_grupo`, `retomar_caso` y `borrar_caso`. Siempre de uno en uno: dos a la vez se pisan |
| `nucleo/crates/puente-ffi/src/conversion.rs` | La traducción del paso 4, que va en la misma confirmación |
| `android/core/puente-nucleo/…/PuenteNucleo.kt` y `ModelosPuente.kt` | Los tipos nuevos y las interfaces de los almacenes. Sin depender de `:deteccion:android` |
| `android/adaptadores/sistema-android/…/AlmacenesDeteccion.kt`, nuevo | Implementa esas interfaces, con `almacenLineaBaseAndroid(contexto)` para la línea base. Un `null` es `NoCreada`; una `IOException`, error de lectura o escritura |
| `android/funcionalidades/inicio/…/InicioViewModel.kt` y `InicioViewModelTest.kt` | Hoy usan `ObservacionPuente` en sus parámetros. Pasan a recibir una sola función `revisar`, para no conocer ningún recolector |
| `android/app/…/InicioFactory.kt` y `MainActivity.kt` | Aquí se conecta todo: crean los dos recolectores y eligen **uno** de los dos: en publicación, `ejecutar_revision_ffi` hasta el PR final. **Es el interruptor para volver atrás** |
| `android/adaptadores/almacenamiento/…/PreferenciasLocales.kt` y `RevisionTipada.kt` | La app no ofrece todavía «Borrar datos». Cuando lo haga, debe llamar a `borrar_datos` y también a `RepositorioRevisionLocal.borrar()`. Si falta el segundo, queda guardado el nombre de la app señalada |

**No existen todavía en Android** los almacenes del paquete, de su marca, de los casos y de los análisis guardados (`AlmacenCache`), ni `AppsInstaladas`, que abre los archivos de cada app. `borrar_datos` borra ahora tres almacenes: línea base, casos y análisis. Todos van en `noBackupFilesDir`. `AlmacenEnArchivo` sirve de base, con un archivo para cada uno. El del paquete puede esperar mientras no haya clave de producción: basta uno que siempre responda que no hay ninguno.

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

Se pierde la diferencia entre crítica y alta. Es mejor añadir `Critica`, pero **en todos estos sitios a la vez**: `Gravedad` en `nucleo/crates/dominio`, el recuento de `resumen.rs`, `conversion.rs` e `InicioEstado.kt`. El recuento y la pantalla solo miran `alta`: si falta uno, un espía confirmado no contaría como urgente.

**Sin sitio en la interfaz actual:** `aviso`, `guia_pasos`, `causas`, `sin_comprobar`, `reglas_excluidas`, `detecciones_sin_activar`, `cambios`, `paquete`, `linea_base` y los casos de respuesta. Ninguna pantalla muestra todavía un hallazgo suelto y P11 no existe. **Hasta tener al menos los pasos de la guía, lo no comprobado y P11, no conviene publicar.**

`RevisionTipada.kt` separa los campos con `|`. Una etiqueta que lo contenga desplaza las columnas y puede perder `abreAlertaEspia`. Hay que cambiarlo por JSON antes de guardar nombres de apps.

## Paso 5 · Retirar lo que sobra

Es el PR final. Solo cuando los pasos anteriores estén probados en desarrollo y cada fila de la equivalencia tenga una decisión.

| Código | Se retira |
| --- | --- |
| `depuracion`, `accesibilidad`, `administradores`, `control_remoto` y `origen` en `nucleo/crates/dominio/src/lib.rs`, y `catalogo.rs` | Una a una, con su prueba, cuando tengan sustituta en la tabla de abajo |
| `MotorDeteccionActual`, `ejecutar_revision` y `ejecutar_revision_ffi` | Cuando no quede ninguna |
| `RecolectorObservacion.kt`; `ObservacionPuente`, `AppPuente`, `ServicioPuente`, `AdminPuente` y `LecturaPuente` en `ModelosPuente.kt`; sus equivalentes `*Ffi` | Después de lo anterior, nunca antes |

Hasta entonces los dos están en el código, pero cada compilación muestra solo uno. **Cambiar al nuevo sin cerrar la tabla dejaría de avisar** de la depuración, por USB o inalámbrica, y de los accesos sueltos.

### Equivalencia

| Regla de la app | En este motor | Falta |
| --- | --- | --- |
| Depuración USB e inalámbrica | Señales `dispositivo.*`, sin regla. También lee el bloqueo de pantalla y las opciones de desarrollador, que la app no mira | Aprobar reglas de configuración |
| Servicio de accesibilidad | ESP-02, TRO-01, TRO-02, ACC-01, ACC-02 y ACC-03 usan `accesibilidad.activo`, siempre con otro acceso | Decidir si se sigue avisando del servicio solo |
| Administrador | ESP-02, ACC-02 y ACC-03, con otros accesos | Lo mismo |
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

- `git revert` del último devuelve el estado anterior sin tocar los demás.
- Hasta el paso 5, volver al motor actual es cambiar `InicioFactory.kt` para que llame otra vez a `ejecutar_revision_ffi`. Ni su recolector ni sus reglas se tocaron.
- Al volver atrás quedan archivos en `noBackupFilesDir`. Los hallazgos guardados con el formato nuevo no los entiende la versión antigua: debe tratarlos como «sin revisión» y no fallar.
- Android no permite instalar una versión menor. Revertir en producción es publicar otra mayor con el código anterior.

## Qué debe enviar el recolector

- **`app.app_del_sistema` y `app.gestionada_por_mdm`** descartan ESP-02, TRO-01, TRO-02, ACC-01 y ACC-02. Deben salir de Android, nunca del nombre del paquete. Si no se pueden leer, `no_comprobable`. El recolector nunca afirma la segunda: **en un teléfono administrado por la empresa, esas reglas también avisan de sus apps**, con el dato en el `sin_comprobar` del hallazgo. La interfaz debe decir que no se pudo comprobar si la gestiona la empresa. Para excluirlas, ver la [propuesta](decisiones/0008-apps-de-la-empresa.md).
- **`iniciador`** y sus certificados, desde API 30. En versiones anteriores, `no_comprobable` con `version_android`.
- **Los certificados en SHA-1 y SHA-256.** El SHA-1 solo sirve para comparar con la fuente pública.
- **`<queries>`** o el permiso equivalente para ver Google Play y las tiendas. Si no se ven, Android devuelve un iniciador nulo. Incluir también `com.android.shell`, para reconocer las instalaciones por ADB.
- **Las fechas de instalación y actualización**, y si la app está habilitada. Sin ellas no se ordenan hechos ni se reutiliza un análisis.
- **La versión y la fecha deben ser de la misma lectura.** `LectorDeApp` ya lo cuida: si la app cambia a mitad, repite.
- **Para S10:** la app deberá declarar `REQUEST_DELETE_PACKAGES`, para abrir la desinstalación, y `HIDE_OVERLAY_WINDOWS`, para ocultar ventanas ajenas desde Android 12. El recolector no los necesita.
- **`app.iniciador_del_sistema`**, necesario para confirmar Google Play y las tiendas.
- **`superposicion.declarado`** es lo que usan las reglas. `concedido` solo se puede leer desde Android 11.

## Qué debe cumplir la interfaz

- Si `paquete.vigencia` no es `vigente`, `guardado_descartado` o `marca_sin_comprobar` son verdaderos o hay `version_perdida`, decirlo sin alarma: la revisión sigue valiendo.
- **P11 se abre solo** con un hallazgo de clasificación `software_espia`. Ninguna otra la abre.
- Mostrar `detecciones_sin_activar` junto al resultado: «Esta versión todavía no busca…». No es un error ni un pendiente de la persona.
- **Estado del teléfono.** `estado_del_telefono` trae nueve datos. Mostrarlos aparte de los avisos, sin colores de alarma ni un total, con `texto`, `por_que`, `cuando_es_normal` y la `nota` si la hay. No repetirlos en `detecciones_sin_activar`. Antes de abrir un ajuste, mostrar el `aviso` de `ajustes_de_riesgo`.
- **`incompleta` ya no cuenta el teléfono**, solo las apps. Lo que falta de él se ve dato por dato.
- **Informe para Seguridad.** `VistaPrevia::nueva` exige `PlanesActivos`. Mostrar el `aviso` antes que nada y todas las `filas`, con `en_claro` primero y el `valor` al lado; si el aviso es de vigilancia, ofrecer antes «pedir ayuda desde otro teléfono»; el botón de aceptar, al final. «Incluir la app que la instaló», desmarcado. Llamar a `aceptar` solo entonces. Guardar los bytes en la caché privada con un nombre que no diga nada, compartirlos con la hoja de Android y borrarlos al volver. No registrar que se exportó.
- **Suplantación.** No pedir `iconos = true` al recolector mientras no haya lista: un icono enorme puede cerrar el proceso. Cuando la haya, leerlos en uno aparte. Cuando la haya, envolver los indicadores con `similitud::ConApariencia`, y mostrar `se_parece_a`.
- **Planes de respuesta.** Crear `PlanesActivos::con_canales` con los canales que verifique Seguridad. Sin ninguno, no ofrecer planes: solo `guia_pasos`. **No usar nunca `de_laboratorio` en la app publicada**, y comprobarlo en el CI.
- Si `abrir_caso` responde `FaltaAviso`, mostrar el texto `se_guarda_aqui` y dar dos botones iguales: guardarlo, o seguir sin guardar con `caso_sin_guardar`. Si el aviso sale en un caso ya guardado, ofrecer también borrarlo.
- Mostrar `Plan::tambien` a la vez que el paso, no en otra pantalla, y sus `avisos` antes del botón. Las preguntas `preguntar_si_teme` y `preguntar_si_hay_alguien` van en la misma pantalla y no bloquean. Si contesta que teme, no se guarda: dejar de preguntar solo mientras la app siga abierta.
- Abrir cada pantalla con `AjustesAndroid`, después de que la persona confirme. Si responde que no hay, probar `ficha.abrir(1)` y después las indicaciones. Volver de Ajustes no significa que el paso esté hecho: mirar otra vez.
- **Comprobar después de desinstalar.** Anotar la hora al cerrarse el diálogo, hacer una revisión de todas las apps, llamar a `observarRetirada` y pasar todo a `comprobar_retirada`. Dar su `presencia()` a la máquina. Si no se puede saber, ofrecer «la desinstalé», que es `DiceQueNoEsta`. Si `desactivada` es verdadero, dar `ConstaDesactivada`. Mostrar `texto()`, lo que faltó y los avisos.
- Con muchos restos, una sola pregunta: «La app que quitaste instaló estas 10. ¿Hay alguna que no reconozcas?». No repetirla en cada revisión si no hay restos nuevos.
- En un grupo, si `sin_caso` no está vacío, abrir esos casos antes de seguir. Si no reconoce a quien instaló, llamar a `avanzar_grupo` con `NecesitaAyuda`.
- Ofrecer conservar la app solo si `puede_conservarla`. Lleva a la pregunta de quién se la pidió.
- En los casos de respuesta, ofrecer siempre «necesito ayuda», usar `FLAG_SECURE` y no mostrar avisos visibles. Si están dañados, decirlo y ofrecer borrarlos.
- Mostrar títulos y explicaciones como texto plano, nunca como HTML.
- Si hay `origen_anterior`, decir «Android ya no indica quién la instaló. El día … constaba que venía de fuera de Google Play».
- Presentar DOB-01, ESP-06 informativa, ESP-07, ESP-08 y ACC-03 como una pregunta, sin colores ni palabras de alarma.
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
- Seguir el [flujo de revisión](flujo-de-revision.md): primero el informe rápido, después el profundo, y no reemplazar el último completo por uno a medias.
- Si hay `historias`, mostrar un aviso por grupo con sus miembros. No llamar troyano ni espía a quien solo consta en `sin_hallazgos`, ni mostrar el nombre interno de la cadena.
- **Avisos sobre la propia Qhawak**, de `observarQhawak`: mostrarlos aparte y no como hallazgos. No bloquean nada, porque una persona puede necesitar un lector de pantalla. Nombrar las apps de accesibilidad que haya.
- **Toque tapado:** solo en tres acciones: aceptar cambios, descartar un caso y borrar los datos. Llamar otra vez a `observarQhawak` con el toque. Si la ventana estaba tapada, no ejecutar y mostrar el texto del aviso. Sin toque, como con un lector de pantalla, o si no se sabe, pedir una segunda confirmación. **Pedir ayuda, leer la guía y cancelar no se rechazan nunca.** Ver S07-R15.
- En un grupo, decir «y N apps más» con `apps_ocultas` y dejar verlas. Mostrar `texto` de cada etapa, no su identificador: «robo de códigos: observada» no es lo que significa.
- Si el reloj marca un año anterior al 2000, decir que hay que corregirlo. El motor no puede hacer la revisión.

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
