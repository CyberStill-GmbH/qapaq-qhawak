# ADR 0010 · Puente UniFFI

**Estado** Aceptada para la fase 2.

## Contexto

El repositorio usaba JNI a mano para un lote de bytes. La arquitectura nueva exige casos de uso y modelos tipados. El usuario pidió migrar a UniFFI por etapas.

## Decisión

Usar UniFFI 0.29.4 con biblioteca `libqhawak.so`. El crate `puente-ffi` no contiene reglas. El perfil release usa `panic = "unwind"` para poder capturar fallos en la frontera. JNA 5.17.0 entra como AAR, porque 5.15.0 dejaba `libjnidispatch.so` de x86_64 alineada a 4 KB. R8 conserva `com.sun.jna` y `uniffi.qhawak`. Las `.so` de 64 bits se comprueban a 16 KB, también dentro del APK.

UniFFI cubre `EjecutarRevision`, `ObtenerResumen`, `ListarHallazgos` y `clasificar_paquete`. El JNI legado se retiró al cubrir ese contrato. No hay dos puentes permanentes.

## Consecuencias

JNA aumenta el peso del APK. Hay que regenerar bindings en cada cambio de API. La alineación de 16 KB se verifica en CI cuando `llvm-readelf` esté disponible.
