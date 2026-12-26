# Integración

Cambios que hacen falta fuera de `deteccion/`. Este motor no los aplica.

## Cómo conectar

1. Depender de `aplicacion`, `dominio` y `reglas`, este sin la función `compilador`.
2. Cargar el paquete con `reglas::leer_paquete`. `ConjuntoReglas` implementa `EvaluadorReglas`.
3. Leer cada observación con `aplicacion::contrato::leer_observacion_app` o `leer_observacion_dispositivo`.
4. Implementar `AlmacenLineaBase`. El formato en reposo lo dan `escribir_linea_base` y `leer_linea_base`; `VersionDesconocida` debe devolverse como error de lectura y cualquier otro error del formato como `Danada`.
5. Llamar a `aplicacion::revisar` fuera del hilo principal y escribir el resultado con `escribir_informe`.
6. Ofrecer `aceptar_cambios` y `borrar_datos` en la interfaz. `aceptar_cambios` recibe el `InformeApp` que la persona vio: la frontera debe conservarlo en memoria mientras se muestre, porque el JSON no lo incluye.

UniFFI puede intercambiar los documentos JSON como bytes, lo que evita duplicar los tipos. La frontera debe contener los pánicos con `catch_unwind`, como indica el ADR 0007. Dos revisiones simultáneas perderían cambios de la línea base: hay que serializarlas.

La versión del contrato se lee siempre del campo `contrato`, un entero en la raíz. Es lo único que ninguna versión futura puede cambiar.

## Qué debe cumplir la interfaz

- **P11 se abre solo** con un hallazgo de clasificación `software_espia`. Ninguna otra la abre.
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
| ADR 0008 | Descartó por entonces la lista externa de stalkerware; su uso está aprobado para la fase B |
| `README.md`, Privacidad | «Procesa los datos en memoria» dejará de ser exacto. El informe sigue sin guardarse, pero habrá una línea base privada |
| ADR 0001 y ADR 0009, catálogo | Exigen distribuir otra versión de la app para actualizarlo. El paquete firmado de la fase E lo contradice y necesitará su propia decisión |
| ADR 0007 | Aquel motor declara `rust-version` 1.85 y este exige 1.89 |
| Manifiesto | Reglas de exclusión de copias y transferencias para la línea base |

Los ADR 0003 a 0009 no están en `main`. La serie completa está en `dotcita/qhawak-backend-ci`, que es la referencia usada aquí.

## CI de Android

`Verificación Android` no tiene filtro de rutas y se ejecuta también con los cambios de este motor. Con el `main` actual falla en `:app:compileDebugKotlin`, porque Java apunta a 1.8 y Kotlin a 17. El motor no toca esos archivos. En `cursor/fase-2-base-android-7999`, el mismo workflow ya termina bien.

## Equivalencia con las reglas de Kotlin

El destino es una sola fuente de verdad en Rust. Las reglas de Kotlin no se borran hasta que cada fila tenga su prueba. Referencia: `Reglas.kt` en `dotcita/qhawak-backend-ci`, commit `be2b984`.

| Regla Kotlin | Regla YAML | Diferencia | Prueba de equivalencia |
| --- | --- | --- | --- |
| `interruptor` USB (FN-01) | Pendiente, fase B | La señal `dispositivo.depuracion_usb` existe. Decidir si el cero es fiable corresponde al recolector | Pendiente |
| `interruptor` y `wifiNoDisponible` (FN-02) | Pendiente, fase B | Antes de API 30 Kotlin muestra un texto informativo; aquí sería `ausente` o `no_comprobable` con `version_android` | Pendiente |
| `opcionesDesarrollador` (FN-09) | Pendiente, fase B | Igual que FN-01 | Pendiente |
| `bloqueoPantalla` (FN-10) | Pendiente, fase B | La señal está invertida: `sin_bloqueo_pantalla` | Pendiente |
| `vpn` (FN-12) | Pendiente, fase B | Sin diferencia prevista | Pendiente |
| `servicioAccesibilidad` (FN-03) | Pendiente, fase B | Kotlin consulta el catálogo de accesibilidad conocida. Falta una señal derivada equivalente | Pendiente |
| `oyenteNotificaciones` (FN-11) | Pendiente, fase B | Kotlin trata igual a toda app preinstalada; aquí sería `salvo: app.app_del_sistema` | Pendiente |
| `administrador` (FN-04) | Pendiente, fase B | Sin diferencia prevista | Pendiente |
| `controlRemoto` (FN-05) | Pendiente, fase B | Falta la señal derivada del catálogo de control remoto | Pendiente |
| `origen` (FN-06) | Pendiente, fase B | Implementada la señal `app.instalador_fuera_de_play`: Play es ausente, otro es presente, sin registrar es no comprobable. Coincide con Kotlin | Señal: `un_instalador_sin_registrar_no_demuestra_origen` |

## Comparación con el backend

El servicio de `dotcita/qhawak-backend-ci` solo publica un catálogo por `GET`. No recibe observaciones ni informes y responde 405 a los demás métodos, así que no hay conflicto. Diferencias:

| Aspecto | Backend | Motor |
| --- | --- | --- |
| Versión | Campo `esquema`, valor 1 | Campo `contrato`, valor 1, y `formato` en el paquete |
| Revisión del contenido | SHA-256 de las entradas | `version` creciente, necesaria para impedir versiones anteriores |
| JSON canónico | Claves en orden alfabético | Campos en el orden de su definición |
| Nombre de paquete | Dos o más segmentos | Igual, y además `android`, el paquete de la plataforma |
| Categorías | `accesibilidad`, `control_remoto` | Sin equivalente todavía. Se resolverá con las señales derivadas de la fase B |

`ReporteSeguridad.kt` comparte un paquete y un motivo de una lista cerrada. No admite los hallazgos nuevos y necesitará motivos propios.
