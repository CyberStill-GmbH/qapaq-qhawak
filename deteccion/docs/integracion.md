# Integración

**En breve.** La app de **desarrollo** usa este motor de principio a fin. La **publicada** sigue con el anterior, y cambiarla espera una decisión sobre la [equivalencia](#equivalencia). Nunca se mezclan los dos. Los requisitos y el diseño están en [S13](../specs/S13-integracion/spec.md).

## Qué está conectado

```mermaid
flowchart LR
    accTitle: Qué motor usa cada compilación
    accDescr: Desarrollo usa el recolector nuevo, Rust nuevo y las reglas incluidas. Publicación usa el recolector y las reglas anteriores. Los dos entregan los mismos hallazgos a las pantallas.
    A{"¿Qué compilación?"} -->|"Desarrollo"| B["RecolectorDeteccion"]
    A -->|"Publicación"| C["RecolectorObservacion"]
    B --> D["ejecutar_deteccion_ffi<br/>reglas incluidas"]
    C --> E["ejecutar_revision_ffi<br/>reglas anteriores"]
    D --> F["Hallazgos de la app"]
    E --> F
    F --> G["Las mismas pantallas"]
```

*Qué mirar: hay un solo interruptor, `MotorDeEstaCompilacion.kt`.*

| Capacidad | En la app de desarrollo | Falta |
| --- | --- | --- |
| Reglas activas, identidad y origen | Conectadas | Medir y aprobar las experimentales |
| Accesos y estado del teléfono (S02, S08) | Se ven como información | Una pantalla propia |
| Línea base | Se guarda y se usa | Pantalla para aceptar cambios |
| Planes y comprobación (S10, S11) | Llegan hasta Kotlin | Pantallas, canal de ayuda y textos aprobados |
| Grafo y cadenas (S03, S04) | Se calculan. No se muestran | Pantalla, y activar las cadenas |
| Análisis de archivos y dos fases (S01, S09) | No | Medir en un teléfono y una pantalla de avance |
| Suplantación (S05) | No | La lista de entidades, con sus certificados |
| Informe para Seguridad (S12) y avisos propios (S07) | No | Pantallas y canal |

## Cambiar la versión publicada

1. Decidir cada fila de la equivalencia.
2. Cambiar `recoleccionDeEstaCompilacion` para que publicación use el nuevo.
3. En el mismo PR, retirar el anterior: `RecolectorObservacion.kt`, `MotorDeteccionActual`, `ejecutar_revision_ffi`, `catalogo.rs` y los tipos que solo él usa.

### Equivalencia

**Cambiar sin decidir esto dejaría de avisar de cosas que hoy se avisan.**

| Hoy avisa la app publicada | Con este motor | Decisión |
| --- | --- | --- |
| Depuración USB e inalámbrica | Consta como dato, sin aviso. DIS-01 avisa y es experimental | ¿Se activa DIS-01? |
| Un servicio de accesibilidad, solo | Consta como acceso, sin alarma. Las reglas piden otro acceso además | ¿Basta con mostrarlo? |
| Una administradora, sola | Igual | ¿Basta con mostrarla? |
| Apps de control remoto, por su catálogo | Solo ESP-04, que usa otra fuente | ¿Se trae el catálogo como pregunta, o se retira? |
| Origen fuera de Google Play | Nunca basta por sí solo | ¿Se deja de avisar? |

## Volver atrás

- Basta con cambiar `recoleccionDeEstaCompilacion`. El recolector y las reglas anteriores siguen intactos.
- Una revisión de un motor no conserva hallazgos del otro.
- Android no permite instalar una versión menor. Revertir en producción es publicar otra mayor.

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

Lo que ya se cumple con las pantallas actuales está en [S13](../specs/S13-integracion/spec.md). Esto vale para las que faltan.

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

## Documentos del repositorio pendientes

El [ADR 0012 de la app](../../docs/arquitectura/decisiones/0012-motor-de-deteccion.md) recoge la integración. Quedan por revisar, cuando se cambie la versión publicada: los ADR 0001, 0003, 0008, 0009 y 0011 de la app, el requisito NFN-01 y la sección de privacidad del README. Todos dicen algo que solo es cierto con el motor anterior.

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
