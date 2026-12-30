# S12 · Diseño

**En breve.** Una función construye la vista previa. Aceptarla es la única manera de obtener los bytes, y ambas salen de la misma lista de datos, así que no pueden diferir.

```mermaid
sequenceDiagram
    accTitle: Exportar un hallazgo
    accDescr: La app pide la vista previa al motor y la enseña. Si la persona acepta, el motor devuelve los bytes y la persona elige con quién compartirlos.
    actor P as Persona
    participant A as App
    participant M as Motor
    P->>A: Quiero contárselo a Seguridad
    A->>M: vista_previa(informe, caso, app)
    M-->>A: Filas en lenguaje claro
    A-->>P: Esto es lo que lleva
    P->>A: Acepto
    A->>M: aceptar()
    M-->>A: Archivo JSON
    P->>A: Elige con quién compartirlo
```

*Qué mirar: los bytes no existen hasta que la persona acepta.*

## Tipos

En `aplicacion::soc`:

```rust
pub struct OpcionesSoc { pub con_instalador: bool }     // apagado si no se dice
pub struct VistaPrevia(/* privado */);
impl VistaPrevia {
    pub fn nueva(planes: &PlanesActivos, informe: &InformeRevision, caso: Option<&Caso>, paquete: &Paquete, opciones: OpcionesSoc) -> Option<Self>;
    pub fn filas(&self) -> Result<Vec<FilaSoc>, ErrorContrato>;   // nombre, valor y su significado
    pub const fn aviso(&self) -> &'static str;                    // siempre
    pub fn aceptar(self) -> Result<Vec<u8>, ErrorContrato>;
}
```

`filas` recorre el mismo documento que se serializa. Un campo sin nombre visible saldría con el del archivo: nunca se esconde. Una prueba compara las filas con las hojas del JSON.

**De dónde salen los datos.** De la revisión de hoy, si la app está. Si no, de su caso, con lo último que se supo de ella y el día del primer aviso. Sin accesos: ahí constan también los que la persona dijo haber quitado. Sin origen ni instalador: solo están en la evidencia, y que aparezcan diría si quiso guardarla.

El esquema está en `contratos/v1/informe-soc.schema.json`.

## Límites de recursos

64 KiB. 32 hallazgos y 32 reglas pendientes: por encima se recorta y se dice.

## Alternativas descartadas

| Alternativa | Motivo |
| --- | --- |
| STIX 2.1 | [ADR 0017](../../docs/decisiones/0017-informe-para-el-soc.md) |
| Exportar el informe completo | Lleva todas las apps |
| Reutilizar la evidencia de S10 | Es opcional y de otro momento: mezclarla daba una app que nunca existió, y revelaba una decisión de la persona |
| Incluir los pasos del caso | «Cortó la conexión» en una duda revela que dijo «me la pidió un desconocido» |
| Incluir a qué entidad se parece | Nombraría otra app |
| Incluir la etiqueta, limpiándola | El paquete y el certificado identifican mejor, y no engañan |
