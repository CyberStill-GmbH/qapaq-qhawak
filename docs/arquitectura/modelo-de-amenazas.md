# Modelo de amenazas (STRIDE)

Alcance: la app Android en el teléfono. No hay portal ni backend en esta etapa.

## Activos

- Inventario de apps, permisos y hallazgos, que permanece en el teléfono.
- Preferencias y última revisión.
- En gestionada, más adelante: sesión y datos declarados en P03/P12.

## Amenazas

| STRIDE | Escenario | Mitigación actual o prevista |
|---|---|---|
| Spoofing | App maliciosa local suplanta un paquete conocido | Coincidencia exacta de paquete; Qhawak propia exige también el certificado de firma. El catálogo no autentica al editor. |
| Tampering | Teléfono vigilado altera lecturas o superpone la UI | Lecturas incompletas se muestran como no comprobables. `FLAG_SECURE` se activa en P04, P11 y P13, también en diálogos. La actividad rechaza toques cuando la ventana está cubierta. |
| Repudiation | No queda rastro de una revisión | La última revisión se guarda en el dispositivo. No hay telemetría. |
| Information disclosure | Robo del equipo o copia entre dispositivos | `allowBackup=false` y reglas de extracción que excluyen todo. Inventario completo nunca se envía. |
| Denial of service | Revisión concurrente o proceso muerto | Una sola revisión a la vez; el estado se restaura desde el almacén local. |
| Elevation of privilege | QR falso o red hostil | P13 aún no existe. El QR se tratará como no confiable. Sin tráfico en claro. Personal no declara `INTERNET`. |

## Límites

Android no permite observar todos los accesos en todas las versiones. Lo no verificable no se presenta como seguro. Instalar fuera de Play no prueba malicia. P11 no se abre hasta aprobar la tabla de señales.
