# Remediación

**En breve.** Qué hace la persona después de un aviso. Hay cuatro planes y ninguno empieza por desinstalar. El plan se cierra por lo que se observa después, no por lo que se pulsó. **Existe en Rust y llega hasta Kotlin; no hay pantallas, los textos no están aprobados y sin un canal de ayuda verificado no se puede abrir ningún plan.**

Los estados están en el [diseño de S10](../specs/S10-remediacion/diseno.md), los textos en las [guías para el SOC](guias-para-el-soc.md) y las garantías con su prueba en [respuesta a incidentes](respuesta-a-incidentes.md).

## Posible espionaje, supervisión o caso ambiguo

```mermaid
flowchart LR
    accTitle: Plan de espionaje
    accDescr: Se avisa antes de guardar nada, se pide ayuda desde otro teléfono y solo si la persona decide seguir se quitan los accesos y se desinstala.
    A["Avisar antes<br/>de guardar"] --> B["Pedir ayuda desde<br/>otro teléfono"]
    B --> C{"¿Decide seguir?"}
    C -->|"Todavía no"| D["No tocar la app"]
    C -->|"Sí"| E["Guardar evidencia,<br/>si quiere"]
    E --> F["Quitar accesos<br/>y desinstalar"]
    F --> G["Comprobar y<br/>cambiar claves"]
```

*Qué mirar: quitarle un acceso ya puede avisar a quien vigila. Por eso la ayuda va antes.*

## Posible troyano bancario

```mermaid
flowchart LR
    accTitle: Plan de troyano
    accDescr: Se corta la conexión, se llama al banco, se quitan los accesos, se desinstala, se comprueba y se cambian las claves.
    A["Cortar la conexión"] --> B["Llamar al banco desde<br/>otro teléfono"]
    B --> C["Quitar accesos"]
    C --> D["Desinstalar"]
    D --> E["Comprobar"]
    E --> F["Cambiar claves desde<br/>otro teléfono"]
```

*Qué mirar: el orden cambia si la persona teme por su seguridad o no contesta. Entonces es ayuda, banco y conexión.*

## Doble uso o por revisar

```mermaid
flowchart TB
    accTitle: Plan de una app dudosa
    accDescr: Se pregunta si la reconoce y quién se la pidió. Solo se conserva si la reconoce y nadie se la pidió.
    A{"¿La reconoces?"} -->|"No, o no sabe"| B["Pedir ayuda"]
    A -->|"Sí"| C{"¿Quién te la pidió?"}
    C -->|"Nadie"| D["Se conserva"]
    C -->|"Un conocido o el trabajo"| B
    C -->|"Un desconocido,<br/>el banco o soporte"| E["Cortar, banco y ayuda"]
```

*Qué mirar: reconocerla no basta. Una llamada falsa también pide decir que sí.*

## Configuración del teléfono

```mermaid
flowchart LR
    accTitle: Plan de configuración
    accDescr: Se explica por qué importa y cuándo es normal, se avisa de que el cambio puede notarse, se abre el ajuste y la siguiente revisión lo comprueba.
    A["Qué es y cuándo<br/>es normal"] --> B["Aviso: el cambio<br/>puede notarse"]
    B --> C["Abrir el ajuste"]
    C --> D["La siguiente revisión<br/>dice si cambió"]
```

*Qué mirar: no abre un caso, porque no hay ninguna app a la que seguir.*

## Cuando no se puede seguir

```mermaid
flowchart TB
    accTitle: Casos bloqueados
    accDescr: Tres intentos, dueña del dispositivo, app del sistema u otro perfil bloquean el plan. Todos llevan a pedir ayuda y solo entonces se ofrece un último recurso.
    A["Tres intentos<br/>sin conseguirlo"] --> Z["Bloqueada"]
    B["Es dueña del<br/>dispositivo"] --> Z
    C["Venía con<br/>el teléfono"] --> Z
    D["Está en<br/>otro perfil"] --> Z
    Z --> E["Pedir ayuda"]
    E --> F["Con Seguridad acompañando:<br/>modo seguro o restablecer"]
```

*Qué mirar: restablecer borra todo. Nunca se ofrece sin ayuda.*

## Qué falta

- Pantallas de los planes y del resultado de la comprobación.
- Un canal de ayuda con teléfono, horario y fecha en que se comprobó.
- La aprobación de los textos por el SOC y por quien acompañe a víctimas de violencia de pareja.
- Probar cada pantalla de Ajustes en teléfonos reales: cambian con cada fabricante.
