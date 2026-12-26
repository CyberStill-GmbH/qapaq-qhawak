# Medición de falsos positivos

**Sin hacer.** Necesita el recolector de la fase C y un teléfono. ESP-02, TRO-01 y ACC-01 seguirán experimentales hasta completarla.

## Para activar una regla

1. Medirla con apps legítimas reales de las siete categorías.
2. Entregar la lista de falsos positivos con su causa.
3. Obtener la aprobación del responsable del proyecto y del SOC.

El umbral se propondrá después de medir, no antes.

## Categorías

Gestores de contraseñas, lectores de pantalla, asistencia remota, bloqueadores de llamadas, automatización, control parental y MDM.

## Cómo medir

1. Elegir las apps de cada categoría por su ficha oficial. Anotar nombre, paquete, versión y fecha.
2. Instalarlas en un teléfono de prueba, sin datos personales. **Nunca malware real.**
3. Conceder los accesos que cada app pide para su uso normal. Medir también sin conceder ninguno.
4. Repetir con cada origen disponible: Play, tienda del fabricante y archivo descargado de la web oficial.
5. Evaluar con el paquete de `laboratorio` y guardar regla, señales, origen y versión de Android.

La muestra debe incluir varias versiones de Android y al menos dos fabricantes.

## Qué anotar

| App | Versión | Categoría | Origen | Regla | ¿Correcto? | Causa |
| --- | --- | --- | --- | --- | --- | --- |
| *Sin datos* | | | | | | |

## Dónde se esperan

Son hipótesis para diseñar la prueba, no resultados.

- **TRO-01:** automatización y asistencia remota instaladas desde un archivo, con lectura de notificaciones.
- **ESP-02:** agentes de empresa instalados a mano, que no muestran icono.
- **ACC-01:** muchas apps útiles de Play. Al ser informativa, importa sobre todo cuántas veces aparece por teléfono.
