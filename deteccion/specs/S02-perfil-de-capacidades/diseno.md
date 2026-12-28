# S02 · Diseño

**En breve.** Una función pura en `dominio` que recibe lo observado y devuelve ocho capacidades con sus evidencias. El recolector añade el detalle de accesibilidad y NFC. *Todo es nuevo salvo lo que se indica.*

## Dónde vive

`dominio::perfil`. No necesita puertos ni crates: no lee nada, solo traduce. Se calcula después de evaluar las reglas y no puede cambiar su resultado.

## Tipos

```rust
pub enum CapacidadReal {
    LeerPantalla, TocarPorLaPersona, InterceptarCodigos, CubrirOtrasApps,
    InstalarApps, ImpedirSuRetirada, Ocultarse, UsarNfc,
}
pub struct EstadoReal {
    pub declarada: NivelReal,
    pub concedida: NivelReal,
    pub activa: NivelReal,
}
pub enum NivelReal {
    Si { alcance: Alcance, raices: BTreeSet<Raiz> },        // alcance: Total o Parcial
    No,
    NoComprobable(Motivo),
    NoAplica,                                               // nunca se muestra como «no»
}
pub struct Perfil {
    pub capacidades: BTreeMap<CapacidadReal, EstadoReal>,   // siempre ocho
    pub control_amplio: Lectura<()>,                        // accesibilidad y administración activas
    pub accesibilidad: Vec<ServicioAccesibilidad>,
    pub nfc: DetalleNfc,                                    // emular y leer, cada uno con su EstadoReal, y grupos
    pub origen: Origen,                                     // existe
    pub origen_anterior: Option<OrigenVisto>,               // existe. Solo si era adverso, como hoy en el informe
}
pub struct ServicioAccesibilidad {
    pub manifiesto: Lectura<ConfiguracionServicio>,
    pub enlazada: Lectura<ConfiguracionServicio>,
}
pub struct ConfiguracionServicio {
    pub capacidades: BTreeSet<CapacidadServicio>,
    pub eventos: BTreeSet<Evento>,
    pub objetivo: Objetivo,                                 // Todas o Concretas
    pub herramienta: Lectura<()>,                           // API 31
}
```

Se llama `CapacidadReal` porque `Capacidad` ya existe y nombra un acceso técnico.

## De acceso a capacidad

```mermaid
flowchart LR
    accTitle: Qué acceso sostiene cada capacidad
    accDescr: La accesibilidad sostiene cinco capacidades. La administración, impedir la retirada. Los demás accesos, una cada uno.
    AC["Accesibilidad"] --> LP["Leer pantalla"]
    AC --> TP["Tocar por la persona"]
    AC --> CO["Cubrir otras apps"]
    AC --> IR["Impedir su retirada"]
    LP --> IC["Interceptar códigos"]
    AD["Administrador"] --> IR
    SM["SMS"] --> IC
    NO["Notificaciones"] --> IC
    SU["Superposición"] --> CO
```

*Qué mirar: la accesibilidad sola abre cinco puertas, pero es un único acceso y en la confianza cuenta una vez.*

`instalar_apps`, `ocultarse` y `usar_nfc` dependen cada una de una sola señal y no se dibujan.

## Algoritmo

1. Por cada nivel de cada capacidad se unen las lecturas de sus fuentes: presente si alguna lo está; si no, `no_comprobable` si alguna lo es; si no, `ausente`. Es la misma regla de tres valores del [ADR 0002](../../docs/decisiones/0002-evaluacion-de-tres-valores.md).
2. En accesibilidad se usa la configuración enlazada para `activa` y la del manifiesto para `declarada`. Si la app tiene varios servicios se unen, porque comparten identidad y datos aunque usen procesos distintos.
3. **Autorizado y sin configuración enlazada:** capacidades del manifiesto, alcance `no_comprobable` (R08).
4. **Sin detalle ninguno,** ni del manifiesto, `accesibilidad.activo` deja `impedir_su_retirada` activa, `tocar_por_la_persona` activa con alcance parcial y `leer_pantalla` y el alcance total de `tocar_por_la_persona` en `no_comprobable`, con la nota «tiene accesibilidad, no se pudo leer qué puede hacer». Las reglas siguen mirando `accesibilidad.activo` y no cambian.
5. Se añade el origen sin mezclar el de hoy con el recordado.

## Contrato v1

Campos **opcionales** nuevos en `observacion-app`: `accesibilidad_servicios`, `nfc_detalle` y el permiso `NFC` declarado. Si este no llega, leer tarjetas vale `no_comprobable`. En el informe, `perfil`. La v1 aún no tiene consumidores, como recuerda el [ADR 0005](../../docs/decisiones/0005-origen-y-tiendas.md), así que no hace falta una v2.

Las apps objetivo son nombres de paquete que elige la app observada: viajan validados como los demás y se quedan en el teléfono.

## Límites de recursos

| Parámetro | Valor |
| --- | --- |
| `max_servicios` por app | *Por medir* |
| `max_objetivos` por servicio | *Por medir.* Al pasarlo se informa el total y se marca `recortada`. Una lista recortada nunca dice cuántas protegidas hay: `no_comprobable` |
| `max_detalle_bytes` por app | *Por medir.* Se reserva dentro de los 64 KiB que ya existen. El recolector lo aplica antes de escribir (R19) |

## Errores

Ninguno propio. Lo ilegible es `no_comprobable` con el `Motivo` que ya existe.

## Alternativas descartadas

| Alternativa | Motivo |
| --- | --- |
| Convertir las ocho capacidades en señales de regla | Duplicaría cada acceso y permitiría contarlo dos veces. Una regla experimental que necesite el detalle usará señales propias, con su medición |
| Un número de peligrosidad por app | El encargo lo prohíbe y ocultaría lo que no se pudo leer |
| Usar solo el manifiesto | La app puede cambiar su objetivo en marcha |
| Rebajar a las herramientas de accesibilidad | Lo declara la propia app |
