# Hoja de ruta

| Fase | Contenido | Estado |
| --- | --- | --- |
| A | Contrato, motor de reglas, línea base, laboratorio | Implementada. Ver [arquitectura](arquitectura.md) |
| B | Indicadores, primeras reglas y crate `firmas` | Implementada. Suplantación y NFC, pospuestas |
| C | Recolector Kotlin, almacén de la línea base y herramienta para medir | Implementada y probada en emulador. Falta en teléfonos y sin conectar a la app |
| D | Análisis de APK. YARA-X se decide con cifras de un arm64 real | Planeada |
| E | Paquete firmado y flujo de desinstalación segura | Planeada |

## Después, sin diseño ni compromiso

- **MDM.** Reconocer apps gestionadas y distribuir reglas por la política corporativa.
- **SIEM.** Enviar solo hallazgos, nunca el inventario, con consentimiento y canal definidos.
- **Play Integrity.** Señal adicional sobre el dispositivo. Exige red y un servidor.
- **Acceso condicional.** Requiere definir qué hacer con un resultado incompleto, para no bloquear a quien solo tiene un teléfono que oculta datos.
