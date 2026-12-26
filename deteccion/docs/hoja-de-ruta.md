# Hoja de ruta

| Fase | Contenido | Estado |
| --- | --- | --- |
| A | Contrato, motor de reglas, línea base, laboratorio | Implementada. Ver [arquitectura](arquitectura.md) |
| B | Indicadores, primeras reglas y crate `firmas` | Implementada. Suplantación y NFC, pospuestas |
| C | Recolector Kotlin, almacén de la línea base y herramienta para medir | Implementada y probada en emulador. Falta en teléfonos y sin conectar a la app |
| D | Análisis de APK. YARA-X se decide con cifras de un arm64 real | Aplazada hasta tener un arm64 real |
| E | Paquete firmado y flujo de desinstalación segura | Implementada en Rust. Faltan la clave de producción, los almacenes de Android y las pantallas |

## Después, sin diseño ni compromiso

- **MDM.** Reconocer las [apps de la empresa](decisiones/0008-apps-de-la-empresa.md), ya propuesto, y distribuir reglas por la política corporativa.
- **SIEM.** Enviar solo hallazgos, nunca el inventario, con consentimiento y canal definidos.
- **Play Integrity.** Señal adicional sobre el dispositivo. Exige red y un servidor.
- **Acceso condicional.** Requiere definir qué hacer con un resultado incompleto, para no bloquear a quien solo tiene un teléfono que oculta datos.
