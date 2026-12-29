# 0017 · Formato del informe para el SOC

**Estado** Aceptada con la entrega 5, según el encargo del motor avanzado, que pide elegir y justificar.

## Contexto

La persona puede exportar un hallazgo para Seguridad. Hay que elegir entre un JSON propio y [STIX 2.1](https://docs.oasis-open.org/cti/stix/v2.1/os/stix-v2.1-os.html), el estándar de OASIS para compartir inteligencia de amenazas.

## Opciones

| Lo que hay que contar | STIX 2.1 | JSON propio |
| --- | --- | --- |
| La app | Objeto `software`: exige `name` y no tiene campo para el certificado que la firma. Haría falta una extensión | Paquete, versión y certificados |
| Lo que no se pudo comprobar | Sin campo propio. Haría falta otra extensión | Es parte del contrato |
| Qué hizo la persona | `course-of-action`, que el propio estándar llama *stub*: solo texto | No se incluye: revelaría sus respuestas |
| La regla que avisó | `indicator` describe un patrón que buscar, no el resultado de una regla en un teléfono | Identificador y versión |
| Que lo lea una herramienta de terceros | Sí, sin las extensiones, que son casi todo | No |

## Decisión

**JSON propio.** Con STIX, lo que Seguridad necesita quedaría en extensiones que ninguna herramienta conoce, y el archivo sería más difícil de leer para la persona antes de compartirlo.

Los nombres se eligen para poder convertirlo después: identificadores de MITRE ATT&CK, SHA-256 y fechas ISO 8601.

## Consecuencias

- Si el SOC adopta una plataforma que importe STIX, la conversión se hace en su lado, con datos de muchos informes, no en el teléfono.
- Hoy no se sabe qué herramienta usa el SOC. Si ya importa STIX, conviene revisar esta decisión.
