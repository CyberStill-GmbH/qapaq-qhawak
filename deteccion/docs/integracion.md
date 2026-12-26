# Integración

Cambios que hacen falta fuera de `deteccion/`. Este motor no los aplica.

## Cómo conectar

1. Depender de `aplicacion`, `dominio`, `reglas` y `firmas`, estos dos sin la función `compilador`.
2. Cargar las reglas con `reglas::leer_paquete(bytes, canal)` y los indicadores con `firmas::leer_indicadores(bytes)`. La versión que se publica debe pedir siempre `Canal::Publicacion`, con el valor fijado en la compilación y no leído de un ajuste.
3. Leer cada observación con `aplicacion::contrato::leer_observacion_app` o `leer_observacion_dispositivo`.
4. Implementar `AlmacenLineaBase`. El formato en reposo lo dan `escribir_linea_base` y `leer_linea_base`; `VersionDesconocida` debe devolverse como error de lectura y cualquier otro error del formato como `Danada`.
5. Llamar a `aplicacion::revisar` fuera del hilo principal y escribir el resultado con `escribir_informe`.
6. Ofrecer `aceptar_cambios` y `borrar_datos` en la interfaz. `aceptar_cambios` recibe el `InformeApp` que la persona vio: la frontera debe conservarlo en memoria mientras se muestre, porque el JSON no lo incluye.

Los paquetes se generan con `qhawak-lab compilar` y `qhawak-lab indicadores`. Todavía no van firmados.

UniFFI puede intercambiar los documentos JSON como bytes, lo que evita duplicar los tipos. La frontera debe contener los pánicos con `catch_unwind`, como indica el ADR 0007. Dos revisiones simultáneas perderían cambios de la línea base: hay que serializarlas.

La versión del contrato se lee siempre del campo `contrato`, un entero en la raíz. Es lo único que ninguna versión futura puede cambiar.

## Recolector de Android

Está en `recolector-android`, en los módulos `nucleo` y `android`. Usa las versiones de `cursor/fase-2-base-android-7999`.

1. Incluir los dos módulos en la compilación. No incluir `laboratorio` ni `app-sintetica`.
2. Declarar en la app `QUERY_ALL_PACKAGES`, ya aprobado en el ADR 0001, y `ACCESS_NETWORK_STATE` para saber si hay VPN. Ninguno da acceso a Internet. Sin ellos funciona y lo dice.
3. Llamar a `recolectorAndroid(contexto).recolectar(...)` fuera del hilo principal. Pasar cada observación por `escribirObservacionApp` o `escribirObservacionDispositivo` y enviarla al núcleo.
4. Pasar `Resumen.inventario` como inventario y mostrar `pendientes` como no revisadas. Con `solo`, el inventario siempre es `null`. Avisar si `sinDescribir` no es cero. `sinFicha` casi siempre cuenta alguna biblioteca. No es una alarma, pero tampoco se revisaron: hay que poder decirlo. Con `InventarioIlegible` ya se entregó el estado del teléfono, pero ninguna app.
5. Conectar `almacenLineaBaseAndroid(contexto)` con el puerto `AlmacenLineaBase` de Rust. Un `null` es `NoCreada` y una `IOException` es error de lectura o escritura. Si el contenido está dañado, lo decide el núcleo.
6. Anotar en disco cuándo empieza y termina una revisión. Si el proceso murió a mitad, repetirla con `recolectorAndroid(contexto, etiquetas = false)`: una app con una etiqueta enorme podría cerrarlo siempre en el mismo punto.
7. Permitir cancelar siempre. El límite de tiempo no cubre la lista de apps.
8. No activar `android:hasFragileUserData`: permitiría conservar la línea base al desinstalar.

**Conviene revisar `RecolectorObservacion.kt` de esa rama.** Lee la accesibilidad solo de `AccessibilityManager`, así que en Android 8 a 13 no ve los servicios que no declaran su tipo de respuesta. Además convierte los fallos de lectura en listas vacías y toma solo el primer firmante.

## Qué debe enviar el recolector

- **`app.app_del_sistema` y `app.gestionada_por_mdm`** descartan ESP-02, TRO-01 y ACC-01. Deben salir de Android, nunca del nombre del paquete. Si no se pueden leer, `no_comprobable`. El recolector nunca afirma la segunda: **en un teléfono administrado por la empresa, esas reglas también avisan de sus apps**, con el dato en el `sin_comprobar` del hallazgo. La interfaz debe decir que no se pudo comprobar si la gestiona la empresa. Para excluirlas hará falta un dato firmado de la administración.
- **`iniciador`** y sus certificados, desde API 30. En versiones anteriores, `no_comprobable` con `version_android`.
- **Los certificados en SHA-1 y SHA-256.** El SHA-1 solo sirve para comparar con la fuente pública.
- **`<queries>`** o el permiso equivalente para ver Google Play y las tiendas. Si no se ven, Android devuelve un iniciador nulo. Incluir también `com.android.shell`, para reconocer las instalaciones por ADB.
- **`app.iniciador_del_sistema`**, necesario para confirmar Google Play y las tiendas.
- **`superposicion.declarado`** es lo que usan las reglas. `concedido` solo se puede leer desde Android 11.

## Qué debe cumplir la interfaz

- **P11 se abre solo** con un hallazgo de clasificación `software_espia`. Ninguna otra la abre.
- Mostrar `detecciones_sin_activar` junto al resultado: «Esta versión todavía no busca…». No es un error ni un pendiente de la persona.
- Mostrar títulos y explicaciones como texto plano, nunca como HTML.
- Presentar DOB-01 y ESP-07 como una pregunta, sin colores ni palabras de alarma.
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
| ADR 0001 y ADR 0009 | Indicar que [0001 · Línea base persistente](decisiones/0001-linea-base-persistente.md) reemplaza en parte la conservación solo en memoria |
| NFN-01 en `docs/requisitos.md` | Admitir la línea base privada y verificar que se excluye de copias |
| ADR 0003 | Las reglas pasarán de Kotlin a Rust cuando se demuestre su equivalencia |
| ADR 0008 | Descartó por entonces la lista externa de stalkerware; el motor ya la usa desde la fase B |
| `README.md`, Privacidad | «Procesa los datos en memoria» dejará de ser exacto. El informe sigue sin guardarse, pero habrá una línea base privada |
| ADR 0001 y ADR 0009, catálogo | Exigen distribuir otra versión de la app para actualizarlo. El paquete firmado de la fase E lo contradice y necesitará su propia decisión |
| ADR 0007 | Aquel motor declara `rust-version` 1.85 y este exige 1.89 |
| ADR 0008 | La superposición concedida sí se puede leer desde Android 11. Ver [límites](limites-de-android.md) |
| Manifiesto | La línea base no necesita reglas propias: `noBackupFilesDir` se excluye siempre |

Los ADR 0003 a 0009 no están en `main`. La serie completa está en `dotcita/qhawak-backend-ci`, que es la referencia usada aquí.

## CI de Android

`Verificación Android` no tiene filtro de rutas y se ejecuta también con los cambios de este motor. Con el `main` actual falla en `:app:compileDebugKotlin`, porque Java apunta a 1.8 y Kotlin a 17. En `claude/motor-deteccion` se corrigió con permiso expreso, fijando Java 17 en `app/build.gradle.kts`. Es el único cambio fuera de `deteccion/`. `cursor/fase-2-base-android-7999` elimina ese archivo, así que al fusionar habrá que quedarse con su versión. En `cursor/fase-2-base-android-7999`, el mismo workflow ya termina bien.

## Equivalencia con las reglas de Kotlin

El destino es una sola fuente de verdad en Rust. Las reglas de Kotlin no se borran hasta que cada fila tenga su prueba. Referencia: `Reglas.kt` en `dotcita/qhawak-backend-ci`, commit `be2b984`.

**Ninguna regla de Kotlin tiene todavía una regla YAML equivalente.** Kotlin avisa de cada ajuste o acceso por separado. Las diez reglas de la fase B buscan combinaciones y apps conocidas. Se complementan.

| Regla Kotlin | En el motor | Diferencia | Prueba de equivalencia |
| --- | --- | --- | --- |
| `interruptor` USB (FN-01) | Señal `dispositivo.depuracion_usb`, sin regla | Decidir si el cero es fiable corresponde al recolector | Pendiente |
| `interruptor` y `wifiNoDisponible` (FN-02) | Señal, sin regla | Antes de API 30 Kotlin muestra un texto informativo; aquí sería `no_comprobable` con `version_android` | Pendiente |
| `opcionesDesarrollador` (FN-09) | Señal, sin regla | Igual que FN-01 | Pendiente |
| `bloqueoPantalla` (FN-10) | Señal `sin_bloqueo_pantalla`, sin regla | Está invertida | Pendiente |
| `vpn` (FN-12) | Señal, sin regla | Sin diferencia prevista | Pendiente |
| `servicioAccesibilidad` (FN-03) | Parcial: ESP-02, TRO-01 y ACC-01 usan `accesibilidad.activo` | Kotlin avisa del servicio solo y consulta un catálogo de accesibilidad conocida. Aquí nunca basta por sí solo y no hay catálogo | Pendiente |
| `oyenteNotificaciones` (FN-11) | Parcial: las mismas tres reglas usan `notificaciones.activo` | Kotlin avisa del acceso solo. Las tres excluyen apps del sistema comprobadas | Pendiente |
| `administrador` (FN-04) | Parcial: ESP-02 usa `administrador.activo` | Kotlin avisa del acceso solo | Pendiente |
| `controlRemoto` (FN-05) | Parcial: ESP-04 reconoce 13 familias de supervisión | Son fuentes distintas. Kotlin usa su propio catálogo de control remoto, que aquí no existe | Pendiente |
| `origen` (FN-06) | Señales `app.origen_play` y `app.instalador_fuera_de_play`, sin regla propia | Kotlin mira solo el instalador. Aquí un iniciador distinto de Play lo desmiente, así que un APK instalado por ADB que diga venir de Play da **otro resultado** | Señal: `distingue_los_cinco_origenes` |
| Sin equivalente | ESP-01, ESP-03, ESP-06, ESP-07, ESP-08, DOB-01 | Kotlin no tiene lista de apps de espionaje ni de doble uso | No aplica |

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
