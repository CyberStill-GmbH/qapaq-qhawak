# S08 · Diseño

**En breve.** Tres señales más en el catálogo, cuatro reglas informativas y una descripción fija de cada dato. La relación con las cadenas es una tabla de dos filas.

## Señales

| Señal | De dónde sale | Nueva |
| --- | --- | --- |
| `dispositivo.certificados_anadidos` | `AndroidCAStore`, nombres que empiezan por `user:` | Sí, Kotlin |
| `dispositivo.con_administracion` | Hay dueño del dispositivo o del perfil | Sí, Kotlin |
| `dispositivo.parche_antiguo` | Fecha del parche y de la revisión | Sí, la calcula el motor |
| Las otras seis | Ya existen | No |

**Parche antiguo:** más de 365 días. *Es una propuesta sin medir.* Cada fabricante entrega los parches a su ritmo y deja de hacerlo en teléfonos con años. Con un plazo corto saldría en casi todos.

## Reglas

| Regla | Condición | Abre |
| --- | --- | --- |
| DIS-01 Depuración activada | USB o inalámbrica | Opciones de desarrollador |
| DIS-02 Sin bloqueo de pantalla | `sin_bloqueo_pantalla` | Seguridad |
| DIS-03 Certificado raíz añadido | `certificados_anadidos` | Seguridad |
| DIS-04 Parche antiguo | `parche_antiguo` | Ajustes |

Todas informativas y experimentales. **Los indicios de root no tienen regla:** nunca se pueden descartar, así que quedaría pendiente en todos los teléfonos. Con administración activa no se excluyen: puede ser la empresa o no, y se dice.

## Descripción

`dominio::estado_del_telefono` da, por dato: estado, por qué importa y cuándo es normal. Es una tabla fija y total, como el perfil de una app: **describe, no acusa**. El informe la lleva en `estado_del_telefono`.

## Relación con una cadena

| Dato | Se menciona si | Frase |
| --- | --- | --- |
| Depuración activada | La app consta como instalada por ADB (`com.android.shell`) | «La depuración está activada, y esta app consta instalada por esa vía» |
| Sin bloqueo de pantalla | CAD-03, vigilante oculta | «Hoy el teléfono no tiene bloqueo de pantalla» |

Va en `contexto`, aparte de las etapas. No dice «quien lo tuvo en la mano»: señalaría a alguien cercano sin prueba, y el bloqueo de hoy no dice cómo estaba entonces. En Android 11 a 13 no consta la instalación por ADB, y la primera frase no saldrá. Las demás no se mencionan nunca: un parche antiguo no explica un troyano que la persona instaló.

## Alternativas descartadas

| Alternativa | Motivo |
| --- | --- |
| Un puntaje de seguridad del teléfono | El encargo lo prohíbe, y suma cosas que no se comparan |
| Regla para la VPN | Muchas personas la usan, y Qhawak podría usar una |
| Nombre del certificado | Puede identificar a la empresa o a la persona |
| Subir la gravedad de una app si hay root | Una cosa no prueba la otra |
