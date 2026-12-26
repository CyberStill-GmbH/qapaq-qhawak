# ADR 0003 · Reglas de interpretación separadas de las lecturas de Android

**Estado** Reemplazado en parte. La separación entre lectura e interpretación sigue; la interpretación oficial vive en Rust detrás de `MotorDeteccion` (ADR 0012), no en `Reglas.kt`.

**Fuente** Rama `dotcita/qhawak-backend-ci`, commit `be2b984848349b311d76c3e6b21b1d44efad71aa` (introducido en `411f35336cc70af837116e9bbf441989451ebecf`). El contenido siguiente se conserva; solo cambia el estado.

## Contexto

Cada comprobación tiene dos partes. La primera lee Android: ajustes globales, servicios de accesibilidad, administradores, inventario e instalador. La segunda decide qué estado, texto y destino de Ajustes corresponde a esa lectura. Hasta ahora ambas vivían en el inspector. Solo podían probarse con un dispositivo o emulador, y el resultado dependía del perfil en que se ejecutaba la prueba. Un emulador limpio rara vez tiene un administrador activo, un instalador ajeno a Google Play o depuración USB activada. Esos casos quedaban sin cobertura automática.

## Decisión

Separar la interpretación en [Reglas.kt](../../app/src/main/java/pe/qapaq/qhawak/Reglas.kt). Este archivo contiene los tipos del informe (`Estado`, `Destino`, `Hallazgo`, `Seccion`), las marcas del catálogo, los destinos de Ajustes y funciones puras que reciben valores ya leídos. Solo usa constantes del SDK que el compilador incorpora como literales, por ejemplo `Settings.ACTION_SECURITY_SETTINGS`. No llama a ninguna clase de Android en tiempo de ejecución.

El [inspector](../../app/src/main/java/pe/qapaq/qhawak/Inspector.kt) conserva las lecturas, el hilo de trabajo y el tratamiento de errores de consulta. Entrega a las reglas valores simples: la cadena de un ajuste, el nivel de API, el paquete y su marca, el instalador. Las reglas devuelven hallazgos.

La limpieza de etiquetas forma parte de las reglas. Usa un conjunto explícito con los doce controles de la propiedad Unicode `Bidi_Control` en lugar de `android.icu`, y evita partir un par sustituto al recortar a 100 caracteres.

Cada regla cita en su comentario el requisito que implementa. Las pruebas JVM llevan el requisito como prefijo del nombre, por ejemplo `fn01_` o `nfn05_`.

## Opciones consideradas

**Robolectric.** Permite ejecutar el inspector completo en la JVM con un Android simulado. Añade una dependencia grande y su comportamiento de `Settings.Global` o `PackageManager` es una reimplementación, no el sistema real. Las diferencias por fabricante y por nivel de API, que son el riesgo principal de esta app, quedarían igual de expuestas.

**Dobles de `PackageManager` y `ContentResolver`.** Exigen envolver cada servicio del sistema en una interfaz propia o usar una biblioteca de mocks. Las pruebas acabarían verificando la forma de las llamadas más que la decisión tomada con el valor devuelto.

**Solo pruebas instrumentadas.** Prueban el sistema real, pero cada caso depende del estado del emulador. Forzar un administrador, un instalador concreto o un interruptor activo requiere preparación con privilegios que el flujo de integración no tiene. Además, cada ejecución tarda minutos.

Adoptamos funciones puras sin dependencias nuevas. Las lecturas siguen cubiertas por pruebas instrumentadas sobre Android real.

## Consecuencias

Hay dos niveles de pruebas con propósitos distintos. Las pruebas JVM recorren todas las ramas de cada regla, incluidos valores que un emulador no produce, como un cero enmascarado en API 37 o un instalador ausente. Las pruebas instrumentadas confirman que las lecturas reales llegan a esas reglas y que la actividad publica el informe. [Plan de pruebas](../pruebas.md)

Una regla nueva debe poder expresarse como función de valores ya leídos. Si necesita consultar Android, la consulta va al inspector. Una regla que use una clase de Android en tiempo de ejecución compilará, pero sus pruebas JVM fallarán con `Method ... not mocked`, porque el módulo no activa valores por defecto para el SDK simulado. Ese fallo es intencionado.

Las pruebas JVM siguen ejecutándose a través de Gradle, y `preBuild` compila el motor Rust. Ejecutarlas en local requiere la misma cadena de Rust que el ensamblado. [Guía del motor](../motor.md) · [Requisitos y aceptación](../requisitos.md)
