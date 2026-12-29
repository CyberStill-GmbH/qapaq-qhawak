# S09 · Revisión inteligente

**En breve.** Primero se miran las señales de todas las apps, que es rápido. Después se abre el archivo solo de las que lo merecen, empezando por la más preocupante. Lo ya analizado no se repite si nada cambió, y un resultado viejo nunca se enseña como de hoy.

## Problema

Abrir el archivo de todas las apps tarda, y la persona necesita ver antes lo urgente. Guardar resultados ahorra tiempo, pero uno viejo puede tranquilizar sin motivo.

## Alcance

- Revisión rápida y profunda, y qué apps pasan de una a otra.
- Orden, progreso, cancelación y límite de tiempo.
- Caché de los análisis de archivo.

## Fuera de alcance

- Vigilar de forma continua o avisar en tiempo real.
- Cuándo se lanza una revisión y cómo se ve: la app (S13).

## Requisitos

### Rápida y profunda

**S09-R01.** La revisión rápida DEBE leer las señales de todas las apps en cada revisión. NO DEBE sacar ninguna señal de la caché.

**S09-R02.** La profunda DEBE incluir una app si tiene un hallazgo, si tiene una regla sin comprobar de gravedad media o mayor, si es nueva, si cambió o no se sabe, o si no tiene un análisis vigente. «Nueva» y «cambió» se miden contra su último análisis terminado, no contra la última revisión: cancelar no puede sacarla de la lista.

**S09-R03.** Un análisis cortado o recortado DEBE constar como «analizado solo en parte». Una app que no pase a la profunda DEBE constar como «archivo sin analizar» o llevar su análisis guardado, si sigue vigente. NO DEBE constar como analizada sin hallazgos.

**S09-R04.** La profunda DEBE ordenarse por: gravedad de los hallazgos, gravedad de lo no comprobado, si gastó su tiempo la última vez, nueva, modificada, sin análisis vigente y paquete. Las que lo gastaron van detrás de las demás del mismo riesgo. La rápida DEBE leer primero las que quedaron pendientes y las que tienen un acceso delicado en marcha. Las mismas entradas DEBEN dar el mismo orden.

**S09-R05.** La profunda NO DEBE quitar ni rebajar ningún hallazgo de la rápida.

### Caché

**S09-R06.** Un análisis guardado DEBE usarse solo si coinciden la identidad de la app, los límites con que se hizo, la versión de las reglas, la de los indicadores y la del motor. La identidad es paquete, versión, instante de actualización, certificados, rutas y tamaño de sus archivos.

**S09-R07.** CUANDO falte cualquier parte de la identidad, el análisis NO DEBE guardarse ni reutilizarse. Un tamaño que Android no deja ver cuenta como parte que falta. La app se analiza igual si se sabe que es la misma instalación.

**S09-R08.** Un análisis cancelado, sin tiempo o ilegible NO DEBE guardarse. Uno parcial por un límite de tamaño SÍ, con su motivo.

**S09-R09.** Todo análisis reutilizado DEBE llevar la fecha en que se hizo.

**S09-R10.** La caché NO DEBE guardar hallazgos, reglas, etiquetas ni accesos. DEBE borrarse con `borrar_datos`.

**S09-R11.** Una caché dañada, de otro formato o por encima de su tamaño DEBE descartarse entera, sin impedir la revisión.

**S09-R12.** CUANDO la lista de apps sea completa, DEBE borrarse lo guardado de las que ya no están.

### Progreso, cancelación y resultado

**S09-R13.** El progreso DEBE contar apps terminadas sobre el total de cada fase. NO DEBE retroceder ni llegar al total antes de terminar.

**S09-R14.** CUANDO la persona cancele o se agote el tiempo, la revisión DEBE parar antes del siguiente bloque de lectura. DEBE distinguir las apps cuyas señales no se leyeron de las que solo quedaron con el archivo sin analizar.

**S09-R15.** Una revisión sin terminar, con la lista de apps incompleta o con alguna app instalada sin leer NO DEBE reemplazar al último resultado válido ni presentarse como completa. Lo que alcanzó a encontrar SÍ DEBE mostrarse.

**S09-R16.** El último resultado válido DEBE llevar el instante en que se hizo. NO DEBE llamarse nunca «actual»: DEBE decir que los accesos pueden haber cambiado desde entonces. CUANDO haya otras reglas, indicadores o motor, o alguna app distinta, DEBE decir además cuál de esas cosas cambió.

**S09-R17.** El motor NO DEBE prometer vigilancia continua. El informe DEBE decir cuándo se hizo la revisión.

## Abusos posibles

| Abuso | Respuesta |
| --- | --- |
| Actualizarse sin cambiar el número de versión, para seguir con el análisis bueno | Cambian el instante de actualización y el tamaño. R06. También la ruta, que lleva una parte al azar en Android 14; en los demás **no está comprobado**. Las señales se leen igual en cada revisión |
| Instalar muchas apps para que la mala quede al final | Se ordena por riesgo, no por llegada. R04 |
| Hacer eterno el análisis de una para que no lleguen las demás | Límite por app, además del total, y turno detrás de las de igual riesgo. R04, R14 |
| Editar la caché para esconder lo encontrado en un archivo | Una edición coherente **no se detecta**. Las reglas no dependen del análisis. R05 |
| Hacer que siempre se cancele | No reemplaza el último resultado, se dice qué faltó y la app sigue en la lista. R02, R15 |

## Límites de Android

| Límite | Fuente | Comprobado |
| --- | --- | --- |
| `lastUpdateTime` cambia con cada instalación y usa el reloj del teléfono | [`PackageInfo`](https://developer.android.com/reference/android/content/pm/PackageInfo#lastUpdateTime) | Documentación |
| Android puede cerrar un proceso en segundo plano en cualquier momento | [Procesos](https://developer.android.com/guide/components/activities/process-lifecycle) | Documentación |
| Una llamada a Android ya empezada no se puede interrumpir | Medición propia: ver [rendimiento](../../docs/rendimiento.md) | Emulador |
