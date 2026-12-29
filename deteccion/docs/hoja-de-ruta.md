# Hoja de ruta

**En breve.** Las fases A, B, C y E están hechas. Desde aquí se trabaja por entregas, con la especificación primero. Las entregas 1 a 5 están hechas; nada está conectado con la app.

## Hecho

| Fase | Contenido | Estado |
| --- | --- | --- |
| A | Contrato, motor de reglas, línea base, laboratorio | Implementada. Ver [arquitectura](arquitectura.md) |
| B | Indicadores, primeras reglas y crate `firmas` | Implementada. Suplantación y NFC, pospuestas |
| C | Recolector Kotlin, almacén de la línea base y herramienta para medir | Implementada y probada en emulador. Falta en teléfonos y sin conectar a la app |
| D | Análisis de APK | Sustituida por S01. YARA-X se decide con cifras de un arm64 real |
| E | Paquete firmado y flujo de desinstalación segura | Implementada en Rust. Faltan la clave de producción, los almacenes de Android y las pantallas |

## Entregas del motor avanzado

| Entrega | Contenido | Estado |
| --- | --- | --- |
| 1 | [Especificaciones](../specs/README.md) de S01 a S04 y S10, [reutilización](reutilizacion.md) y [arquitectura](arquitectura.md#arquitectura-objetivo) | Aprobada el 2026-12-28 |
| 2 | S01, S02 y S03, y el control de [trazabilidad](trazabilidad.md) en el CI | Implementada en Rust y Kotlin, sin conectar. Faltan medidas en un teléfono |
| 3 | S04, S07 y S09: [cadenas](cadenas-de-ataque.md), evasiones y [revisión en dos fases](flujo-de-revision.md) | Implementada en Rust y Kotlin, sin conectar. Cadenas y NFC-01, experimentales. Ver la [revisión](revision-entrega-3.md). Faltan medidas en un teléfono |
| 4 | S10 y S11. Se detiene para revisar las [guías con el SOC](guias-para-el-soc.md) | Implementada, sin conectar. Textos sin aprobar. Ver la [revisión](revision-entrega-4.md) |
| 5 | S05, S06, S08 y S12: suplantación, [familias](familias.md), estado del teléfono e informe para el SOC | Implementada, sin conectar. S05, apagada hasta tener la lista con certificados. Ver la [revisión](revision-entrega-5.md) |
| 6 | S13, documentación final y revisión adversaria | Bloqueada hasta que los PR 1 y 3 estén en `main` |

## Después, sin diseño ni compromiso

- **MDM.** Reconocer las [apps de la empresa](decisiones/0008-apps-de-la-empresa.md), ya propuesto, y distribuir reglas por la política corporativa.
- **SIEM.** Enviar solo hallazgos, nunca el inventario, con consentimiento y canal definidos.
- **Play Integrity.** Señal adicional sobre el dispositivo. Exige red y un servidor.
- **Acceso condicional.** Requiere definir qué hacer con un resultado incompleto, para no bloquear a quien solo tiene un teléfono que oculta datos.
