# Medición de falsos positivos

**Sin hacer.** La herramienta existe y funciona en emulador. Falta medir en teléfonos. ESP-02, ESP-08, TRO-01, TRO-02, ACC-01, ACC-02 y ACC-03 siguen experimentales hasta completarla.

## Para activar una regla

1. Medirla con apps legítimas reales de las siete categorías.
2. Entregar la lista de falsos positivos con su causa.
3. Obtener la aprobación del responsable del proyecto y del SOC.

El umbral se propondrá después de medir, no antes.

## Qué instalar en el teléfono

Categorías: gestores de contraseñas, lectores de pantalla, asistencia remota, bloqueadores de llamadas, automatización, control parental y MDM.

- Elegir cada app por su ficha oficial. **Nunca malware real.**
- Concederle los accesos que pide para su uso normal. Una app sin accesibilidad activa no cuenta para ninguna, salvo ESP-08.
- Repetir con cada origen disponible: Play, tienda del fabricante y archivo de la web oficial.
- Incluir varias versiones de Android y al menos dos fabricantes.

## Pasos

Hacen falta `adb`, `gh` y Rust en el ordenador, y la depuración USB activada en el teléfono. Los comandos son de PowerShell, desde `deteccion/nucleo-rust`.

1. Descargar la herramienta de la última ejecución correcta del CI y comprobarla. Sustituir `ID` por el número de la ejecución.

   ```powershell
   gh run download ID -n laboratorio -D ../medicion
   ```

   ```powershell
   Get-FileHash ../medicion/laboratorio-debug.apk; Select-String laboratorio-debug ../medicion/SHA256SUMS
   ```

2. Instalarla. No tiene icono, no usa la red y solo se instala con `-t`.

   ```powershell
   adb install -t -r ../medicion/laboratorio-debug.apk
   ```

3. Exportar. Muestra cuántas apps vio y cuántas exportó.

   ```powershell
   adb shell am instrument -w pe.qapaq.qhawak.laboratorio/.ExportarMedicion
   ```

4. Traer el archivo. Con `cmd /c`, porque PowerShell cambiaría su codificación.

   ```powershell
   cmd /c "adb exec-out run-as pe.qapaq.qhawak.laboratorio cat files/medicion.jsonl > ..\medicion\medicion.jsonl"
   ```

5. Evaluarlo con las reglas de laboratorio, que incluyen las experimentales.

   ```powershell
   cargo run -q -p cli -- medir ../medicion/reglas.json ../medicion/indicadores.json 2026-12-26 ../medicion/medicion.jsonl
   ```

6. Anotar cada línea en la tabla de abajo. `hallazgo` en una app legítima es un falso positivo. `pendiente` indica que faltó un dato.

7. Al acabar, borrar todo del teléfono.

   ```powershell
   adb uninstall pe.qapaq.qhawak.laboratorio
   ```

   Después, desactivar la depuración USB y borrar `../medicion/medicion.jsonl` cuando ya no haga falta.

## Qué contiene el archivo

Las observaciones de las apps con accesibilidad, lectura de notificaciones o administración en uso, las que las instalaron y las que se pidan. Son 60 como máximo; si hay más, no se exporta nada. De las demás, solo cuántas son, y en `sin_leer`, de cuántas no se pudo leer algún acceso. También el nivel de API, el parche de seguridad, tiempos y memoria. No incluye modelo, número de serie, cuentas ni otro identificador. **Sí muestra nombres de apps de la persona**: no debe salir del equipo ni subirse al repositorio.

**ESP-08 no depende de los accesos:** sus apps solo salen si se piden. Se puede pedir una app concreta con `-e paquetes nombre.del.paquete`.

## Otros datos pendientes de un teléfono

- **Tienda de Samsung.** Instalar una app desde la Galaxy Store y exportar. La tienda aparece como `instalador` e `iniciador` de esa app y tiene su propia línea, con sus certificados. Hay que contrastarlos con otra fuente antes de añadirla a `firmas/tiendas.yaml`.
- **Traccar.** Instalarlo desde Google Play y exportar con `-e paquetes org.traccar.client`. Su `certificados_sha1` debe coincidir con el de `firmas/reclasificacion.yaml`.
- **Google Play.** En cualquier app instalada desde Play, comprobar que `iniciador` es `com.android.vending` y que `app.iniciador_del_sistema` está `presente`.
- **Firmas de supervisión.** Lo mismo que en Traccar, con las apps de supervisión que se instalen para medir ESP-08.

## Qué anotar

| App | Versión | Categoría | Origen | Android y fabricante | Regla | ¿Correcto? | Causa |
| --- | --- | --- | --- | --- | --- | --- | --- |
| *Sin datos* | | | | | | | |

## Dónde se esperan

Son hipótesis para diseñar la prueba, no resultados.

- **TRO-01:** automatización y asistencia remota instaladas desde un archivo, con lectura de notificaciones.
- **ESP-02:** agentes de empresa instalados a mano, que no muestran icono.
- **TRO-02:** lo mismo que TRO-01, y además apps de mensajes y relojes instalados desde un archivo.
- **ACC-02:** apps instaladas por ADB, apps cuya tienda ya no está y herramientas de desarrollo.
- **ACC-03:** gestión de la empresa, asistencia remota, antirrobo y control parental instalados fuera de Play, y apps del fabricante que su tienda actualiza.
- **ACC-01:** muchas apps útiles de Play. Al ser informativa, importa sobre todo cuántas veces aparece por teléfono.
