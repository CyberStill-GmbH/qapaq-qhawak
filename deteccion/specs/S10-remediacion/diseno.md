# S10 · Diseño

**En breve.** Se amplía la máquina de respuesta que ya existe en `dominio`; no se crea otra. Se añade un catálogo de pasos que dice qué pantalla abrir, qué mirar y qué hacer si falla. Kotlin abre la pantalla y observa; Rust decide. *Implementado en la entrega 4, sin conectar con la app.*

## Estados

```mermaid
stateDiagram-v2
    accTitle: Plan de respuesta
    accDescr: Según el tipo se pide ayuda, se protege o se pregunta. Luego se retiran accesos, se desinstala y se comprueba. Si no se puede, queda bloqueada y se pide ayuda.
    [*] --> Clasificar
    Clasificar --> PedirAyuda: espionaje o ambiguo
    Clasificar --> Proteger: posible troyano
    Clasificar --> Confirmar: doble uso o por revisar
    Clasificar --> Ajustar: configuración
    Confirmar --> Reconocida: la conoce y nadie se la pidió
    Confirmar --> PedirAyuda: se la pidieron o no está segura
    Confirmar --> PedirAyuda: no la conoce
    PedirAyuda --> RetirarAccesos: decide continuar
    Proteger --> RetirarAccesos
    RetirarAccesos --> Desinstalar
    Desinstalar --> Comprobar
    Comprobar --> Recuperar: ya no está
    Comprobar --> Bloqueada: sigue presente
    Bloqueada --> PedirAyuda
```

*Qué mirar: ninguna flecha lleva de clasificar a desinstalar.* `Recuperar`, `Reconocida` y `Ajustar` terminan el plan. Pedir ayuda está disponible en todos los estados y no se dibuja. Si un desconocido le pidió instalarla, `PedirAyuda` lleva también los pasos de `Proteger`, que no esperan a la ayuda.

| Estado del encargo | En el código que existe | Cambio |
| --- | --- | --- |
| Clasificar | `clasificar`, `Ruta` | Ninguno. ACC-01 sigue en `Reconocer`, aunque su guía sea revisar en Ajustes |
| Ajustar | — | `ajustes_de_riesgo`, sin caso: no hay una app a la que seguir. La revisión siguiente dice si cambió. Lo usan las reglas DIS de [S08](../S08-estado-del-dispositivo/diseno.md), con un aviso de que el cambio puede notarse |
| PedirAyuda | `Paso::PedirAyuda` | Ninguno |
| Proteger | `CortarConexion`, `LlamarAlBanco`, `UsarOtroTelefono` | Ninguno |
| Confirmar y Reconocida | `Reconocer`, `Cierre::Conservada` | Segunda pregunta, `quien_la_pidio`, antes de conservar (R32) |
| — | `GuardarEvidencia` | Opcional, con el evento nuevo `EvidenciaOmitida`. `completar_evidencia` deja de reabrir el paso si se omitió |
| RetirarAccesos | `QuitarAccesos` | Añade notificaciones y superposición, y un orden |
| Desinstalar, Comprobar, Recuperar | Iguales | Si no se puede comprobar, `DiceQueNoEsta` deja seguir y cierra como `sin_comprobar` |
| Bloqueada | Tres intentos y `PedirAyuda` | Estado visible, con su motivo |

**Sin comprobar o con los accesos recuperados,** se vuelve a `RetirarAccesos`, como hoy. `Bloqueada` llega al tercer intento, no al primero: el diagrama lo resume.

**Dos datos que hoy son uno.** `Caso` guarda la evidencia al abrirse. Se separan: `Observado`, que ya existe, sirve para continuar y reabrir e incluye los identificadores de reglas; y `Evidencia`, que se crea solo si la persona acepta entregarla. El aviso de espionaje va antes de `abrir_caso`.

**Cambios sobre decisiones aprobadas.** Son cinco: evidencia opcional y no creada por adelantado, una pregunta más antes de «la reconozco», dos accesos más por retirar, bloqueo visible y un camino propio para la configuración. Se proponen en el [ADR 0015](../../docs/decisiones/0015-plan-de-remediacion.md), sin editar el 0010.

## Tipos

```rust
pub struct FichaPaso {                    // `dominio/src/ficha.rs`
    pub accion: AccionSistema,
    pub alternativa: AccionSistema,       // el último recurso es `Indicaciones`
    pub comprobacion: ComoSeComprueba,
    pub si_falla: SiFalla,
}
pub enum PasoConcreto { Quitar(AccesoRetirable), QuitarInstalacion, Desactivar, Desinstalar, CortarConexion, Ajuste(SenalDispositivo) }
pub enum AccesoRetirable { Accesibilidad, Administrador, Notificaciones, Superposicion }  // en este orden
pub enum MotivoBloqueo { Intentos, DuenaDelDispositivo, DelSistema, OtroPerfil }
pub struct Plan { pub paso, pub tambien, pub avisos, pub preguntar_si_teme, pub bloqueo, pub ultimo_recurso }  // Caso::plan()
pub struct PlanDeGrupo { pub por_responder, pub comunes: Vec<Paso>, pub por_app: Vec<PasoDeApp>, pub instaladores }
```

`PasoConcreto::ficha(nivel_api)` es una función total: el compilador obliga a cubrir todas las combinaciones. Los pasos que no abren una pantalla, como llamar al banco, no tienen ficha.

## Orden de la protección

| Situación | Orden |
| --- | --- |
| Solo posible troyano | Conexión, banco |
| Teme, o no contestó | Ayuda, banco, conexión |
| No teme, y la guio un desconocido o hay alguien conectado | Conexión, banco, ayuda |
| No teme, los demás | Ayuda, conexión, banco |

El temor cambia el orden, nunca lo que se ofrece: los que falten están en `Plan::tambien` y se aceptan en cualquier orden. **Ocultar «cortar la conexión» hasta tener ayuda dejaría a la víctima de una llamada en curso con el atacante dentro.**

```kotlin
// módulo `nucleo`, implementado en `android`
interface AbridorDeAjustes { fun abrir(accion: AccionSistema): Apertura }   // Abierta, SinPantalla, NoEsDelSistema
```

## Pasos

| Paso | Acción | Alternativa | Comprobación | Si falla |
| --- | --- | --- | --- | --- |
| Accesibilidad | `ACTION_ACCESSIBILITY_SETTINGS`, API 5. Solo la lista | `ACTION_SETTINGS` e indicaciones | `accesibilidad.concedido` | Contar intento. Ofrecer ayuda |
| Administrador | Componente `com.android.settings/.DeviceAdminSettings`. No es API pública | `ACTION_SECURITY_SETTINGS` e indicaciones | `administrador.concedido` | Contar intento. No ofrecer desinstalar |
| Notificaciones | API 30 o más: `ACTION_NOTIFICATION_LISTENER_DETAIL_SETTINGS` con el componente | `ACTION_NOTIFICATION_LISTENER_SETTINGS`, API 22 | `notificaciones.concedido` | Contar intento |
| Superposición | `ACTION_MANAGE_OVERLAY_PERMISSION`. Con el paquete hasta API 29 | `ACTION_APPLICATION_DETAILS_SETTINGS` | `superposicion.concedido`. Hasta Android 10, la palabra de la persona | Contar intento |
| Desinstalar | `ACTION_DELETE` con el paquete | `ACTION_APPLICATION_DETAILS_SETTINGS` | Inventario completo sin la app | Volver a accesos |
| Cortar conexión | `ACTION_AIRPLANE_MODE_SETTINGS` | `ACTION_WIRELESS_SETTINGS` | La palabra de la persona: el wifi puede seguir encendido en modo avión | Indicaciones por escrito |
| Quitar el permiso de instalar apps (R20) | `ACTION_MANAGE_UNKNOWN_APP_SOURCES`, API 26, con el paquete | `ACTION_SECURITY_SETTINGS` | `instalar_apps.concedido`. Hasta Android 10, la palabra de la persona | Indicaciones |

Se mira `concedido` y no `activo`: incluye el servicio autorizado que Android aún no ha puesto en marcha.

La superposición no figura entre los requisitos para desinstalar. Si Android 10 no deja comprobarla, el plan no se detiene. Si consta que la tiene, se pide quitarla y la persona puede seguir sin eso.

`ACTION_UNINSTALL_PACKAGE` está obsoleta desde API 29 y no se usa. El permiso `REQUEST_DELETE_PACKAGES` debe declararlo la app: está anotado en [integración](../../docs/integracion.md).

## Casos difíciles

| Caso | Cómo se reconoce | Salida |
| --- | --- | --- |
| Cierra Ajustes | La persona vuelve y el acceso sigue activo, o lo dice | Reintentar. Al tercero, `Bloqueada` |
| Es administradora | `administrador.activo` | Paso previo obligatorio |
| Es dueña del dispositivo o del perfil | Hay dueño y la app figura entre los administradores. Si no se distingue cuál es, se trata como posible | `Bloqueada` con ayuda. Si la puso la empresa, el MDM. Si nadie la reconoce, puede exigir restablecer |
| Viene preinstalada | `app.app_del_sistema` | Ficha de la app para desactivarla, si el fabricante lo permite. Se cierra como derivada, nunca como retirada |
| Está en otro perfil | No se puede ver. La persona dice que la encuentra ahí | Indicaciones para abrirla en ese perfil. Sin comprobación automática |
| Se reinstala | Vuelve a aparecer un caso retirado | Reabrir. Revisar el instalador del grafo |
| La retira otra persona | Desaparece sola | No saltar ayuda, banco ni claves. Como hoy |

## Varias apps

```mermaid
flowchart TB
    accTitle: Orden con dos apps
    accDescr: Primero se protege a la persona. Después se retiran los accesos de las que tienen hallazgo. Luego se desinstala la que instala, si tiene hallazgo, y al final la instalada.
    A["Cortar conexión y llamar al banco,<br/>o pedir ayuda"] --> B["Retirar accesos de las<br/>que tienen hallazgo"]
    B --> C{"¿La que instala tiene hallazgo?"}
    C -->|"Sí"| D["Desinstalar la que instala"]
    C -->|"No"| E{"¿La reconoce?"}
    C -->|"Ya no está"| F["Decirlo"]
    D --> G["Desinstalar la otra"]
    E -->|"Sí"| G
    E -->|"No o no sabe"| H["Pedir ayuda y quitarle<br/>el permiso de instalar"]
    H --> G
    F --> G
```

*Qué mirar: la que instala sale antes, para que no vuelva a poner la otra.*

## Lo que se decidió al implementar

Aprobado el 2026-12-29 en el [ADR 0016](../../docs/decisiones/0016-ajustes-al-plan-de-remediacion.md).

| Punto | Decisión |
| --- | --- |
| Evidencia | Se crea en su paso, con la revisión de ese momento y antes de quitar nada. Saltarla la borra. Un caso reabierto es nuevo: no la hereda y pregunta una vez |
| Caso sin guardar | `caso_sin_guardar` da el mismo plan en memoria. Se pierde al cerrar la app |
| Canal de ayuda | `abrir_caso` y `caso_sin_guardar` exigen `PlanesActivos`. En publicación solo se obtiene con `con_canales`, que rechaza una lista vacía |
| Bloqueo | Se guarda con su motivo y no se borra al recibir ayuda. Desaparece si la app se retira |
| App que venía con el teléfono | Que falte en la lista no la da por retirada. Si consta desactivada, termina como `desactivada`; si no, como `sin_comprobar` o `derivada` |
| Temor | `sin_temor`. Guardar «teme» lo dejaría al alcance de quien vigila. No contestar y temer son lo mismo en el archivo |
| Conservar | Pasa siempre por `quien_la_pidio`. `guiada` no se borra nunca |
| Firmas y permiso de instalar | `Observado` recuerda hasta 16 firmas anteriores y si alguna versión pidió instalar: actualizarse no borra el rastro |
| Instalador sin reconocer | La app aplica `NecesitaAyuda` a los casos del grupo. Así la ayuda queda guardada y se puede dar por recibida |
| Grupo | `avanzar_grupo` aplica a todos los casos lo que vale para todos, como haber llamado al banco. En el plan, un paso común está hecho solo si lo está en todos los que lo piden. La respuesta sobre un instalador sin aviso no se guarda: al volver se pregunta otra vez |
| Casos ya guardados | Se abren igual. Los campos nuevos faltan si valen lo de antes. Probado con archivos de la entrega 3 en nueve puntos del camino |

## Contrato del MDM

*Solo definido, en [solicitud](../../contratos/v1/solicitud-mdm.schema.json) y [respuesta](../../contratos/v1/respuesta-mdm.schema.json). No se implementa ni se ofrece.*

```json
{
  "contrato": 1,
  "tipo": "solicitud_mdm",
  "accion": "suspender",
  "paquete": "com.ejemplo.app",
  "certificados_sha256": ["…"],
  "caso": "128 bits al azar, en hexadecimal",
  "motivo": "posible_troyano",
  "decision_de_seguridad": null,
  "caduca": "2026-12-31"
}
```

- `accion`: `suspender` o `levantar`. `motivo`: `posible_troyano`, `posible_espionaje` o `ambiguo`.
- `decision_de_seguridad` es la referencia de un registro de Seguridad que el receptor consulta. Con `posible_espionaje` o `ambiguo` es obligatoria. Cómo se comprueba lo define quien opere el MDM: *pendiente*.
- Respuesta: `aceptada`, `rechazada` o `no_disponible`, con un motivo cerrado, entre ellos `es_administradora`.
- En Android, el dueño del dispositivo o del perfil usa [`setPackagesSuspended`](https://developer.android.com/reference/android/app/admin/DevicePolicyManager), que devuelve los paquetes que no pudo suspender. Una app suspendida no abre pantallas ni muestra avisos, pero sigue instalada: el caso no se cierra.

## Límites de recursos

Los que ya existen: 50 casos y 1 MiB. Un plan de grupo muestra como máximo las apps visibles de S04.

## Errores

`EventoFueraDeLugar` y los de `AlmacenCasos`, que ya existen. No poder abrir una pantalla no es un error del núcleo: es la respuesta `SinPantalla` y lleva a la alternativa.

## Alternativas descartadas

| Alternativa | Motivo |
| --- | --- |
| Crate `respuesta` | La máquina ya vive en `dominio` sin dependencias. Moverla no aporta y rompe pruebas. [ADR 0014](../../docs/decisiones/0014-crates-nuevos.md) |
| Quitar los accesos con un servicio de accesibilidad propio | Tocaría por la persona, y Qhawak tendría el mismo poder que persigue |
| Desinstalar con `PackageInstaller.uninstall` | También muestra el diálogo a una app corriente. No aporta frente a `ACTION_DELETE` y exige recibir su respuesta |
| Dar por buena la respuesta «la reconozco» | A la víctima de una llamada falsa le hicieron instalar la app: la reconoce |
| Evidencia obligatoria, como hoy | Puede poner en riesgo a quien está vigilado |
