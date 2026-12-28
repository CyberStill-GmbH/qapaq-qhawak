# S03 · Diseño

**En breve.** Un crate nuevo, `correlacion`, construye el grafo con lo observado y lo recordado. Los tipos viven en `dominio`. La confianza sale de dos tablas cerradas que se pueden leer enteras aquí. *Todo es nuevo salvo lo que se indica.*

## Tipos

```rust
pub enum Nodo {
    App(Paquete),
    Certificado(HuellaSha256),
    Instalador { paquete: Paquete, estado: EstadoInstalador },
    Acceso { app: Paquete, capacidad: Capacidad },
    Artefacto { app: Paquete, sha256: HuellaSha256, tipo: TipoArtefacto },
    Cambio { app: Paquete, cual: CambioApp },
}
pub enum EstadoInstalador { Presente, Retirado, SinConfirmar, Sistema }
pub struct Relacion { pub tipo: TipoRelacion, pub de: IdNodo, pub a: IdNodo, pub como: Procedencia, pub cuando: Intervalo }
pub enum Procedencia {
    Observada { fuente: Fuente, revision: Fecha },
    Deducida { fuente: Fuente, de: Vec<IdRelacion> },
}
pub struct Indicio { pub raiz: Raiz, pub fuerza: Fuerza, pub sostiene: Hipotesis, pub senal: IdSenal }
pub enum Fuerza { Contexto, Apoyo, Fuerte, Determinante }
pub struct IniciadorVisto { pub paquete: Paquete, pub certificados: Option<BTreeSet<HuellaSha256>>, pub del_sistema: bool, pub visto: Fecha }
pub enum Hipotesis { Espionaje, Supervision, DobleUso, Troyano, ReleNfc, ControlAmplio }
```

La evidencia se llama `Indicio` en el código porque `Evidencia` ya existe y es lo que se entrega a Seguridad en un caso. `Intervalo` se define en [S04](../S04-cadenas-de-ataque/diseno.md#tiempo).

`RegistroApp`, que existe, gana dos campos opcionales: `primer_iniciador` y `ultimo_iniciador`. `OrigenVisto` no cambia y las reglas siguen usándolo igual. Una línea base anterior se lee sin ellos.

La hipótesis sale de la clasificación: `software_espia` y `vigilancia_o_control_remoto` son `Espionaje`; `app_de_supervision`, `Supervision`; `doble_uso`, `DobleUso`; `troyano_bancario`, `Troyano`. En `revisar`, ACC-01, ACC-02 y ACC-03 son `ControlAmplio`, NFC-01 es `ReleNfc` y ESP-03, ESP-06, ESP-07 y ESP-08 son la de su familia. Una regla nueva debe declararla. `ControlAmplio` no acusa: es «tiene mucho control».

**Fecha de `instalo`.** Con un solo iniciador visto y sin actualización, la de instalación. Si la app se actualizó, el intervalo va de la instalación a la fecha en que se vio ese iniciador.

## Puerto

```rust
// aplicacion, implementado por `correlacion`
pub trait Correlador {
    fn correlacionar(&self, entrada: &EntradaCorrelacion<'_>, limites: &LimitesGrafo) -> Correlacion;
}
```

No devuelve error: lo que no cabe queda `recortado`. `revisar` lo llama al final, con los resultados de las reglas ya cerrados.

## Ejemplo: instalador retirado

```mermaid
flowchart LR
    accTitle: Grafo de un troyano cuyo instalador se borró
    accDescr: El instalador retirado instaló la app, según una revisión anterior. La app obtuvo accesibilidad y administración, observadas hoy.
    I["Instalador<br/>retirado"] -->|"instaló · observada el 20/12"| A["App señalada"]
    C["Certificado"] -->|"firmó · observada hoy"| A
    A -->|"obtuvo · observada hoy"| X["Accesibilidad"]
    A -->|"obtuvo · observada hoy"| Y["Administración"]
    C -->|"firmó · observada hoy"| B["Otra app<br/>solo para revisar"]
```

*Qué mirar: cada flecha lleva su fecha, y la otra app no recibe ningún hallazgo.*

## Fuerza de cada evidencia

Tabla cerrada en `dominio::indicio`, sin valor por defecto: una señal nueva no compila hasta decidir su fila.

| Evidencia | Raíz | Fuerza | Sostiene |
| --- | --- | --- | --- |
| Paquete y certificado de una misma familia de espionaje | `identidad` | Determinante | Espionaje |
| Paquete y certificado de una app de supervisión | `identidad` | Determinante | Supervisión |
| Paquete y certificado de una app de doble uso | `identidad` | Determinante | Doble uso |
| Certificado de una familia, sin su paquete | `identidad` | Fuerte | La de esa familia |
| Paquete de una familia, sin su certificado | `identidad` | Apoyo | La de esa familia |
| Accesibilidad activa que lee la pantalla y toca, con alcance total, según el servicio enlazado o su manifiesto | `accesibilidad` | Fuerte | Cualquiera |
| Accesibilidad activa, con menos capacidades o sin saber cuáles | `accesibilidad` | Apoyo | Cualquiera |
| Administrador activo | `administrador` | Apoyo | Cualquiera |
| Notificaciones activas | `notificaciones` | Apoyo | Cualquiera |
| SMS concedido | `sms` | Apoyo | Cualquiera |
| Superposición concedida | `superposicion` | Apoyo | Cualquiera |
| Instalar apps concedido | `instalar_apps` | Apoyo | Cualquiera |
| Ubicación, micrófono, cámara, llamadas o contactos, concedidos | Una por acceso | Apoyo | Espionaje |
| Sin icono visible | `apariencia` | Apoyo | Cualquiera |
| Emula una tarjeta NFC | `nfc` | Apoyo | Relé NFC |
| Cambió el certificado | `certificado` | Apoyo | Cualquiera |
| APK, DEX o ELF incrustado, carga dinámica, anomalías de estructura, manifiesto con otra versión o paquete | `contenido_oculto`, una para todas | Apoyo, **sin pasar de fila** | Cualquiera |
| Referencia de código, como método, con su acceso concedido o activo | La del acceso que usa | Apoyo | La de ese acceso |
| Referencia de código solo como texto, o con el acceso solo declarado | La del acceso que usa | Contexto | La de ese acceso |
| Reflexión, entropía alta | `contenido_oculto` | Contexto | Cualquiera |
| Origen fuera de Play, de hoy o recordado | `origen` | Contexto | Cualquiera |
| Permiso `NFC`, uso de apps, VPN, `cambio_permisos_*`, arranque automático, primer plano, sin límite de batería, instalada hace poco | Una por señal | Contexto | Cualquiera |
| Paquete de supervisión o doble uso con otra firma | `identidad` | Apoyo | La de esa familia |
| Origen Play, tienda verificada, iniciador del sistema u origen sin confirmar | `origen` | Contexto | Cualquiera |
| Señales `dispositivo.*` | Una por señal | Contexto | Cualquiera, hasta S08 |
| Nivel `activo` de un acceso sin fila propia | La del acceso | Igual que concedido | La de ese acceso |
| Cualquier acceso solo declarado | La del acceso | Contexto | Cualquiera |
| Es del sistema o la gestiona la empresa | No es evidencia | — | Ninguna: solo excluye reglas, como hoy |

**«Sin pasar de fila»:** `contenido_oculto` se muestra, pero no cuenta al elegir la fila de la tabla siguiente. Los protectores comerciales dejan el mismo rastro que un troyano, y una app legítima de asistencia protegida subiría de «baja» a «media» sin motivo.

## Tabla de combinaciones

Se cuentan raíces distintas que sostienen la hipótesis, después de R15. Vale la primera fila que se cumpla.

| Determinantes | Fuertes | Apoyos | Confianza |
| --- | --- | --- | --- |
| 1 o más | — | — | Alta |
| 0 | 2 o más | — | Alta |
| 0 | 1 | 1 o más | Media |
| 0 | 1 | 0 | Baja |
| 0 | 0 | 2 o más | Baja |
| 0 | 0 | 0 o 1 | Sin respaldo suficiente: no se afirma nada |

La tabla es conservadora a propósito: muchos permisos sueltos, como los de una app de mensajería, nunca pasan de «baja». Es una convención documentada, no una probabilidad medida.

## Algoritmo

1. Ordenar apps por paquete y crear nodos de app, certificado y acceso.
2. Añadir el instalador: el primero adverso recordado y el de hoy, si son distintos. Si hoy no consta, el último recordado en su lugar. Sin iniciador en esa versión de Android, ninguno.
3. Añadir cambios y, si hay análisis, artefactos.
4. Deducir certificados compartidos a partir de dos `firmo` observadas.
5. Si se supera un tope, conservar por la prioridad de R22 y marcar `recortado`.
6. Calcular los indicios por app y su confianza por hipótesis.

El recorrido es en anchura, con conjunto de visitados y tope de saltos. Todo usa `BTreeMap` y `BTreeSet`: el orden no depende de la memoria.

No se usa `petgraph`: con recorridos de pocos saltos, dos mapas ordenados bastan y el resultado es determinista sin más cuidado.

## Límites de recursos

| Parámetro | Valor |
| --- | --- |
| Apps | 2000, el que ya existe |
| `max_nodos`, `max_relaciones` | *Por medir* con 2000 apps sintéticas |
| `max_saltos` | 2: instalador, app y lo que esa app instaló. Es lo que piden las cadenas de S04 |

## Alternativas descartadas

| Alternativa | Motivo |
| --- | --- |
| Guardar el grafo | Sería un historial del teléfono, valioso para quien espía. Se recalcula |
| Recordar también los orígenes buenos | Un troyano podría heredar la confianza de una app anterior. Decidido en el ADR 0005 |
| Pesos numéricos | Aparentan una precisión que nadie ha medido |
| Dar un hallazgo a toda app con el mismo certificado | Un mismo autor puede tener apps legítimas y de vigilancia |
