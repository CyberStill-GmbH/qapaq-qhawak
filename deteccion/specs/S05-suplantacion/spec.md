# S05 · Suplantación

**En breve.** Reconoce una app que imita el nombre y el icono de otra protegida, como la de un banco. **Está construida y apagada:** necesita una lista aprobada con el certificado de cada original, y hoy está vacía.

## Problema

Un troyano se presenta como la app de una entidad conocida. El nombre visible y el icono los elige su autor, y puede usar letras de otro alfabeto que se ven iguales.

## Alcance

- Comparar nombre visible, icono y paquete de cada app con los de una lista de apps protegidas.
- Medir umbrales y decir con qué datos.

## Fuera de alcance

- Decidir qué apps se protegen. Hay 25 [candidatas](../../docs/propuesta-apps-protegidas.md), sin certificados.
- Páginas web falsas y pantallas que un troyano dibuja sobre otra app: no se ven desde fuera.
- La propia Qhawak: es S07.

## Requisitos

**S05-R01.** Mientras la lista esté vacía, la capacidad DEBE quedar inactiva: no se leen iconos, no se compara nada y el informe DEBE declararlo entre lo que esta versión no busca.

**S05-R02.** Una app protegida DEBE tener al menos un paquete, un certificado SHA-256 y un nombre. Sin certificado NO DEBE admitirse: no se podría reconocer a la original.

**S05-R03.** Una app firmada por una entidad de la lista NO DEBE señalarse nunca, tampoco frente a otra entidad ni si esa app no está en la lista. Las apps de una entidad DEBEN ir juntas. CUANDO el certificado no se pueda leer, lo que coincida DEBE quedar sin comprobar.

**S05-R04.** Antes de comparar, el nombre DEBE normalizarse: compatibilidad Unicode, caracteres que se confunden según UTS 39, mayúsculas, tildes, espacios y caracteres invisibles.

**S05-R05.** El parecido entre nombres DEBE ajustarse a su longitud. Un nombre de menos de seis letras solo DEBE coincidir si es igual después de normalizar. También DEBE coincidir uno que lleve todas las palabras propias del protegido y añada otras.

**S05-R06.** Las palabras comunes, como «banco», «app» o «móvil», NO DEBEN bastar para que dos nombres se parezcan.

**S05-R07.** El icono DEBE llegar ya reducido a un tamaño fijo. Un icono con pocos bordes NO DEBE compararse, y el fondo NO DEBE contar: dos marcas pequeñas y distintas sobre un fondo liso se parecerían.

**S05-R08.** Nombre, icono o paquete, por separado, NO DEBEN bastar para un hallazgo. DEBEN mirarse el nombre de la app y el que se ve en el lanzador, que pueden ser distintos.

**S05-R09.** Los umbrales DEBEN salir de una medición publicada en el repositorio, con sus datos y sus límites.

**S05-R10.** Una etiqueta o un icono que no se pudo leer DEBE dejar la señal sin comprobar, no ausente.

**S05-R11.** El informe DEBE decir a qué entidad se parece, y el hallazgo, que puede ser legítima. NO DEBE afirmar que es falsa. NO DEBE empezar por preguntar si la reconoce: quien instaló una copia de su banco cree que sí. DEBE pedir ayuda y avisar al banco.

**S05-R12.** Comparar DEBE tener un coste acotado: tamaño de la lista, longitud del nombre y del icono.

## Abusos posibles

| Abuso | Respuesta |
| --- | --- |
| Letras de otro alfabeto, o cifras, que se ven iguales | R04 |
| Un nombre inocente en la app y otro en el lanzador | Se miran los dos. R08 |
| Añadir «Perú», «Token» o «2» al nombre | Se compara también por palabras, sin las comunes. R05, R06 |
| Icono recortado, más claro o con marco | La huella tolera cambios pequeños. Uno grande la burla |
| Nombre y icono propios, sin parecido | **No se detecta.** Lo miran las reglas de comportamiento |
| Cambiar el icono después de la revisión | Se vuelve a leer si la app cambió |

## Límites de Android

| Límite | Fuente | Comprobado |
| --- | --- | --- |
| La etiqueta y el icono son recursos de la otra app: cargarlos puede fallar o ser caro. **Un icono enorme puede agotar la memoria:** la lectura falla y consta, pero no se ha probado con uno hostil. Hay que hacerlo antes de activar esto | [`PackageItemInfo.loadIcon`](https://developer.android.com/reference/android/content/pm/PackageItemInfo) y [límites](../../docs/limites-de-android.md) | Etiqueta, en emulador |
| El lanzador del fabricante puede mostrar otra forma u otro color de icono | [Iconos adaptables](https://developer.android.com/develop/ui/views/launch/icon_design_adaptive) | Documentación |
| Dos apps con el mismo paquete no pueden convivir: si está la falsa, no está la original | [Identificador de la app](https://developer.android.com/build/configure-app-module) | Documentación |
