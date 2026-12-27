# Respuesta a incidentes

**Existe en el motor:** la guía de cada hallazgo, la que resulta de combinarlos y la máquina de estados que acompaña hasta desinstalar. **Falta:** las pantallas, los diálogos de Android y los teléfonos de ayuda.

## Guías

| Guía | Cuándo | Primer paso |
| --- | --- | --- |
| `pedir_ayuda_antes_de_desinstalar` | Posible software espía o app de supervisión | Pedir ayuda a Seguridad desde otro teléfono. Desinstalar puede alertar a quien la instaló |
| `cortar_conexion_y_llamar_al_banco` | Posible troyano bancario | Cortar la conexión y llamar al banco desde otro teléfono |
| `prudente` | No se distingue espionaje de troyano | No usar apps bancarias ni escribir claves en este teléfono |
| `confirmar_si_la_reconoces` | App de doble uso, coincidencia solo por el nombre con una de supervisión o de doble uso, o control amplio (ACC-03) | Decir si la reconoce. Si no la instaló, pedir ayuda a Seguridad desde otro teléfono antes de desinstalar |
| `revisar_en_ajustes` | Configuración o app por revisar | Comprobar en Ajustes si se reconoce y se autorizó |

En ACC-03, si la persona no la reconoce, el caso sigue los pasos de la guía prudente: ayuda, otro teléfono para el banco y nada de desinstalar todavía.

La guía prudente tiene cuatro pasos, y el informe los entrega en este orden en `guia_pasos`:

1. No uses apps bancarias ni escribas claves en este teléfono.
2. Desde otro teléfono, revisa tus cuentas y llama al banco si ves algo raro.
3. Pide ayuda a Seguridad desde otro teléfono.
4. No desinstales la app todavía.

El compilador impide combinar una clasificación con una guía incompatible. Si en una app concurren espionaje y troyano, aunque uno esté sin comprobar, su guía es la prudente. Los hallazgos de apps distintas conservan cada uno la suya: la interfaz debe dar prioridad a la prudente si coinciden en el mismo teléfono.

## Desinstalación segura

El motivo de cada decisión está en [0010](decisiones/0010-respuesta-y-desinstalacion.md).

```mermaid
stateDiagram-v2
    [*] --> Reconocer: duda
    [*] --> PedirAyuda: espionaje, vigilancia o caso ambiguo
    [*] --> CortarConexion: solo posible troyano
    Reconocer --> [*]: la reconoce
    Reconocer --> PedirAyuda: no la reconoce
    PedirAyuda --> UsarOtroTelefono
    PedirAyuda --> CortarConexion: también puede ser troyano
    UsarOtroTelefono --> GuardarEvidencia
    CortarConexion --> LlamarAlBanco
    LlamarAlBanco --> GuardarEvidencia
    LlamarAlBanco --> UsarOtroTelefono: con ayuda
    GuardarEvidencia --> QuitarAccesos
    QuitarAccesos --> Desinstalar: comprobado sin accesos
    Desinstalar --> QuitarAccesos: los recuperó
    Desinstalar --> Comprobar: se cerró el diálogo
    Comprobar --> QuitarAccesos: sigue instalada
    Comprobar --> PedirAyuda: tres intentos
    QuitarAccesos --> PedirAyuda: tres intentos
    Comprobar --> RecuperarCuentas: ya no está
    RecuperarCuentas --> [*]
```

Desde cualquier paso se puede pedir ayuda. Después de recibirla, Seguridad puede cerrar el caso y seguirlo fuera de la app.

| Situación | Qué pasa | Prueba |
| --- | --- | --- |
| Cada camino completo | Termina cerrado | `camino_completo_de_un_posible_troyano`, `camino_completo_con_ayuda_y_tras_no_reconocerla` |
| Espionaje, vigilancia o caso ambiguo | Empieza pidiendo ayuda | `espionaje_y_casos_ambiguos_empiezan_pidiendo_ayuda` |
| Posible troyano y espionaje a la vez | Pide ayuda y también avisa al banco | `un_troyano_que_puede_ser_espionaje_pide_ayuda_y_avisa_al_banco` |
| Otra app o caso pide ayuda | El troyano también, aunque la revisión no trajera las dos | `los_casos_abiertos_cuentan_aunque_la_revision_no_traiga_su_app` |
| La app no se deja quitar los accesos | Al tercer intento pide ayuda, y Seguridad puede cerrar | `si_la_app_no_se_deja_quitar_los_accesos_se_pide_ayuda` |
| Abandono y vuelta | Sigue donde estaba y mira otra vez el teléfono | `abandonar_y_retomar_vuelve_a_mirar_el_telefono` |
| Eventos en cualquier orden | No se salta ningún paso y siempre se puede terminar | `ningun_orden_salta_un_paso`, `siempre_se_puede_terminar` |
| La app desaparece sola | No se saltan la ayuda ni el banco | `si_desaparece_sola_no_se_saltan_la_ayuda_ni_el_banco` |
| Un caso cerrado, sin cambios | Se olvida al pasar su plazo, que la app configura. 90 días es una propuesta para Seguridad | `un_caso_cerrado_caduca_en_su_plazo` |
| Un caso cerrado, y algo cambia | Se reabre | `un_caso_cerrado_se_reabre_si_algo_cambia`, `un_caso_cerrado_se_reabre_si_la_misma_regla_se_agrava`, `una_app_retirada_que_vuelve_reabre_su_caso` |
| Quitarle los accesos como pide el caso | No lo reabre | `seguir_los_pasos_no_reabre_el_caso` |
| Los casos guardados están dañados | Se dice. No se tapan: hay que borrarlos | `un_fallo_no_cambia_lo_guardado` |
| No se puede guardar | El caso no avanza | `un_fallo_no_cambia_lo_guardado` |

Los teléfonos de ayuda y del banco están pendientes. Deben salir de fuentes oficiales y no se incluyen hasta verificarlos.
