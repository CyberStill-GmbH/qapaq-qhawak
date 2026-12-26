# ADR 0005 · Contrato de marcas entre Rust y Kotlin

**Estado** Reemplazado en parte. Las marcas 0, 1 y 2 siguen en el dominio; el contrato JNI de bytes lo sustituye UniFFI (ADR 0010).

**Fuente** Rama `dotcita/qhawak-backend-ci`, commit `be2b984848349b311d76c3e6b21b1d44efad71aa` (introducido en `411f35336cc70af837116e9bbf441989451ebecf`). El contenido siguiente se conserva; solo cambia el estado.

## Contexto

El clasificador Rust devuelve un byte por paquete y Kotlin decide qué significa ese byte en el informe. [ADR 0002](0002-motor.md) Al principio los valores 1 y 2 aparecían como literales a ambos lados. Un cambio en uno de los dos lenguajes podía compilar y pasar sus propias pruebas aunque el otro siguiera usando el valor anterior. JNI no comprueba tipos ni rangos de un `byte[]`. Además, Kotlin representa `Byte` con signo, de modo que un valor mayor que 127 se leería como negativo.

## Decisión

Las marcas son bits disjuntos de un byte. El cero significa ausencia de coincidencia.

| Nombre | Valor | Rust | Kotlin |
| --- | --- | --- | --- |
| Ninguna | 0 | `NINGUNA` | `Marca.NINGUNA` |
| Control remoto | 1 | `CONTROL_REMOTO` | `Marca.CONTROL_REMOTO` |
| Accesibilidad | 2 | `ACCESIBILIDAD` | `Marca.ACCESIBILIDAD` |

Las constantes tienen el mismo nombre a ambos lados y cada una remite a la otra en su comentario. [lib.rs](../../native/src/lib.rs) · [Reglas.kt](../../app/src/main/java/pe/qapaq/qhawak/Reglas.kt) Kotlin consulta cada marca con una operación de bits, por ejemplo `marca and Marca.ACCESIBILIDAD != 0`, y nunca por igualdad. Así un paquete podría llevar dos marcas sin cambiar las reglas existentes.

El formato del lote tiene estas reglas, cada una con su prueba:

| Regla | Dónde se aplica | Prueba |
| --- | --- | --- |
| Los identificadores se separan con un byte cero. Un identificador que lo contenga se rechaza antes de cruzar JNI. | `codificarLote` en [Motor.kt](../../app/src/main/java/pe/qapaq/qhawak/Motor.kt) | `nfn03_separaLosIdentificadoresConUnByteCero`, `nfn03_rechazaUnIdentificadorQueContieneElSeparador` |
| Un lote vacío no cruza JNI. | `Motor.clasificar` | `cargaLaBibliotecaNativaYConservaElOrdenDelLote` |
| La respuesta tiene exactamente una marca por identificador. Otra cardinalidad es un error. | `decodificarMarcas`, `asociarMarcas` | `nfn03_exigeUnaMarcaPorPaquete` |
| Cada byte se lee sin signo y solo puede contener bits de `Marca.CONOCIDAS`. Otro bit es un error y deja el catálogo indisponible. | `decodificarMarcas` | `nfn03_conservaElOrdenYAceptaLasMarcasDelContrato`, `nfn03_rechazaBitsFueraDelContratoLeidosSinSigno` |
| La marca en la posición *i* corresponde al identificador en la posición *i*. | `clasificar_lote`, `asociarMarcas` | `conserva_posiciones_duplicados_y_desconocidos_en_el_lote_jni`, `nfn03_asociaCadaPaqueteConLaMarcaDeSuPosicion` |
| Las marcas son potencias de dos distintas. | Constantes Rust | `las_marcas_son_bits_disjuntos` |

La verificación cruzada ocurre en la prueba instrumentada `cargaLaBibliotecaNativaYConservaElOrdenDelLote`. Carga la biblioteca real en Android y compara su respuesta con las constantes de Kotlin. Si un valor Rust cambia sin su par Kotlin, esa prueba falla. Las pruebas Rust y JVM comprueban cada lado por separado.

## Opciones consideradas

**Generar las constantes desde una única fuente**, por ejemplo con un script de Gradle que lea `lib.rs`. Elimina la duplicación, pero añade una etapa de compilación para tres valores. La prueba cruzada da la misma garantía con menos piezas.

**Exponer las constantes por JNI** con una función nativa por marca. Dejarían de ser constantes de compilación y las reglas no podrían probarse en la JVM, porque leerlas requeriría cargar la biblioteca.

**Valores enumerados en lugar de bits.** Son más legibles en un registro, pero impiden que un paquete tenga dos marcas sin una nueva combinación por cada par.

## Consecuencias

El byte admite ocho marcas. Si hicieran falta más, el formato de respuesta debe cambiar y este ADR debe sustituirse.

Kotlin rechaza bits fuera de `Marca.CONOCIDAS`. Una marca nueva en Rust sin su constante en Kotlin hace fallar la clasificación completa. El informe muestra entonces control remoto «Sin verificar» y los servicios de accesibilidad sin catálogo, en lugar de interpretar a medias un valor desconocido. Al añadir una marca hay que ampliar `Marca.CONOCIDAS`.

Para añadir una marca:

1. Elige la siguiente potencia de dos libre y declárala en `lib.rs` con un comentario que nombre su par en Kotlin.
2. Declara la constante con el mismo nombre y valor en `object Marca` de `Reglas.kt` y añádela a `Marca.CONOCIDAS`.
3. Añade los identificadores al catálogo con una prueba de coincidencia exacta y otra con un identificador parecido.
4. Amplía `las_marcas_son_bits_disjuntos` con la nueva constante.
5. Escribe la regla en `Reglas.kt` con una operación de bits y su prueba JVM con el requisito como prefijo.
6. Añade a `cargaLaBibliotecaNativaYConservaElOrdenDelLote` un paquete con la nueva marca.
7. Actualiza los requisitos y este ADR. [Guía de contribución](../../CONTRIBUTING.md)
