# ADR 0002 · Clasificación de paquetes en Rust

**Estado** Aceptada. El crate y el puente JNI están en `nucleo/` y `android/app` tras el traslado de carpetas; el mecanismo JNI no cambia en este paso.

La revisión contrasta los identificadores visibles con un catálogo pequeño de aplicaciones de control remoto y de accesibilidad. Android entrega los datos mediante servicios del sistema. Kotlin consulta esos servicios y prepara un lote de identificadores delimitados por un byte cero. Los nombres de paquete de Android permiten usar ese separador. Una llamada JNI devuelve un byte de marcas por entrada y conserva el orden.

La implementación Rust usa coincidencias exactas sobre bytes. El valor 1 identifica control remoto y el valor 2 identifica un nombre conocido de accesibilidad. Un cero indica ausencia de coincidencia en este catálogo. Los identificadores pueden coincidir con aplicaciones distribuidas por otras fuentes. Una coincidencia no autentica la firma ni implica actividad de control remoto en curso.

Esta división mantiene las APIs y las decisiones de presentación en Kotlin. Introduce compilación cruzada y copias de datos en la frontera JNI. La clasificación íntegra en Kotlin también sería viable. La elección responde al requisito del proyecto. Para evaluar su rendimiento extremo a extremo hace falta cronometrar una revisión en dispositivo, incluyendo consultas de Android y serialización. El microbenchmark mide únicamente el cotejo de nombres. [Guía del motor](../motor.md)
