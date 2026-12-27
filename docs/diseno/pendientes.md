# Pendientes de diseño

Lista de lo que el prompt maestro pide y el código todavía no tiene. P05 Inicio ya tiene pantalla propia. P06, P09 y P10 no están implementadas. Las otras pestañas del uso diario siguen provisionales.

## Pantallas P01–P13

| ID | Pantalla | Referencia | Estado en el código |
| --- | --- | --- | --- |
| P01 | Splash | `docs/diseno/referencia/pantallas/01-splash.png` | `SplashPantalla` y la API SplashScreen. Ficha: [P01-splash.md](pantallas/P01-splash.md). |
| P02 | Bienvenida | `docs/diseno/referencia/pantallas/02-bienvenida-1.png` | `BienvenidaPantalla`. Ficha: [P02-bienvenida.md](pantallas/P02-bienvenida.md). |
| P03 | Versión gestionada | `docs/diseno/referencia/pantallas/03-bienvenida-gestionada.png` | `GestionadaPantalla`, solo `gestionada`. Ficha: [P03-gestionada.md](pantallas/P03-gestionada.md). P04 sigue ausente. |
| P04 | Inicio de sesión | `docs/diseno/referencia/pantallas/04-inicio-sesion.png` | No hay ruta ni adaptador de identidad. |
| P05 | Inicio | `docs/diseno/referencia/pantallas/05-inicio.png` | Implementada en `InicioPantalla`. Ficha: [P05-inicio.md](pantallas/P05-inicio.md). Diferencias: [desviaciones.md](desviaciones.md). |
| P06 | Hallazgos | `docs/diseno/referencia/pantallas/06-hallazgos.png` | Lista en `ListaHallazgosPantalla`. Ficha: [P06-hallazgos.md](pantallas/P06-hallazgos.md). |
| P07 | Apps y accesos | `docs/diseno/referencia/pantallas/07-apps-accesos.png` | `AccesosPantalla`. Ficha: [P07-accesos.md](pantallas/P07-accesos.md). |
| P08 | Ajustes | `docs/diseno/referencia/pantallas/08-ajustes.png` | `AjustesPantalla`. Ficha: [P08-ajustes.md](pantallas/P08-ajustes.md). |
| P09 | Detalle del hallazgo | `docs/diseno/referencia/pantallas/09-detalle-hallazgo.png` | `DetalleHallazgoPantalla`. Ficha: [P09-detalle.md](pantallas/P09-detalle.md). |
| P10 | Guía para resolver | `docs/diseno/referencia/pantallas/10-guia-resolver.png` | `GuiaHallazgoPantalla`. Ficha: [P10-guia.md](pantallas/P10-guia.md). |
| P11 | Alerta de software espía | `docs/diseno/referencia/pantallas/11-alerta-software-espia.png` | `AlertaEspiaPantalla`. Ficha: [P11-alerta.md](pantallas/P11-alerta.md). `abre_alerta_espia` permanece en `false`. |
| P12 | Mi organización | `docs/diseno/referencia/pantallas/12-mi-organizacion.png` | No hay ruta. Solo `gestionada`. |
| P13 | Vincular con mi organización | `docs/diseno/referencia/pantallas/13-vincular-codigo-qr.png` | No hay ruta. La app no genera códigos. |

## Destinos sin diseño

El prompt pide declarar la ruta, mostrar una pantalla provisional con título y botón atrás, y anotarlos aquí. `Rutas.PROVISIONAL = "provisional/{titulo}"` está registrada en `MainActivity`. `PantallaProvisional` muestra el título, el texto de `provisional_destino` y un atrás de 48 dp.

| Destino | Origen previsto | Estado |
| --- | --- | --- |
| Centro de avisos (campana) | P05, P06, P07, P08 | Inicio abre `provisional/Avisos`. No hay centro de avisos ni punto de no leídos. Las otras pestañas no tienen campana. |
| Detalle de un hallazgo | Tarjeta urgente de P05; filas de P06 | Inicio abre `provisional/Detalle del hallazgo` cuando `unSoloUrgente()` es verdadero. P09 no existe. |
| Hallazgos por revisar | Métrica de P05 | Inicio abre `provisional/Hallazgos por revisar`. No abre P06 con filtro. |
| Reconocidos | Métrica de P05 | Inicio abre `provisional/Reconocidos`. No abre P06 con filtro. |
| Lista de apps por categoría | Filas de P07 | Sin ruta. P07 no existe. |
| Ajustes → Avisos | P08 | Sin ruta. |
| Ajustes → Apps reconocidas | P08 | Sin ruta. |
| Ajustes → Privacidad | P08 | Sin ruta. |
| Ajustes → Acerca de | P08 | Sin ruta. |
| Ayuda de inicio de sesión | Enlace de P04 | Sin ruta. P04 no existe. |
| Ver más recomendaciones | P11 | Sin ruta. P11 no existe. |

## P05 todavía incompleta respecto a la ficha

El detalle de cada diferencia está en [desviaciones.md](desviaciones.md). Queda pendiente de producto, no de esta documentación:

- Punto verde de avisos sin leer.
- Destinos reales P06 filtrado, P07 y P09.
- Iconos en la barra de pestañas.
- Categorías de acceso de P07 y FN-11 en el conteo de apps sensibles.
- `ReconocerHallazgo`, para que la métrica «Reconocidos» pueda cambiar por una acción de la persona.

## Sistema de diseño incompleto respecto al uso real

El detalle de cada componente está en [sistema-de-diseno.md](sistema-de-diseno.md).

- Set de iconos como `VectorDrawable`. Hoy `IconoLinea` dibuja en `Canvas` campana, reloj, triángulo, apps, advertencia, escudo y atrás.
- Escudo oficial de Qapaq Qhawak. El lanzador usa `ic_qhawak.xml` provisional. Inicio usa el escudo de línea.
- Ilustraciones de P01, P02, P03 y P13 como `VectorDrawable`.
- Logo de Microsoft para el botón de Entra ID, cuando exista P04.
- Aplicar estilo de texto en `BotonPrincipal` y en las pestañas provisionales restantes.
- Iconos de pestaña.
- Pulsación de fila completa en `FilaNavegable` y `FilaInterruptor`.
- `PestanasSubrayadas` con subrayado y toque.
- `CampoTexto` con tokens de superficie de campo, iconos y visibilidad de contraseña.
- Movimiento de 150–300 ms y respeto de «quitar animaciones».
- Uso de `fondoAlerta` en P11. `FLAG_SECURE` se activa al entrar en P04, P11 y P13.

## Navegación y flujo de entrada

- Decidir el destino inicial según primera vez, variante y sesión (sección 7 del prompt). Hoy el destino inicial es siempre Inicio.
- Ocultar la barra inferior en splash, bienvenida, sesión, detalle, guía, alerta y organización. Hoy se oculta solo en `provisional/{titulo}`.
- Conservar filtro y desplazamiento de Hallazgos cuando exista P06.
- Abrir el hallazgo desde un aviso del sistema. No hay notificaciones.
- Campana en P06, P07 y P08.

## Datos y casos de uso que las pantallas van a leer

- `ListarHallazgos` ya cruza el puente; falta la lista P06.
- `apps_con_accesos_sensibles` y `categorias_accesos_comprobadas` ya cruzan el puente. Inicio muestra «Conteo parcial» porque hoy solo se comprueban accesibilidad y administración. P07 aún no lista categorías ni cantidades.
- Completar el conteo cuando existan FN-11 y las demás lecturas de P07 (notificaciones, superposición, cámara, micrófono, ubicación).
- Reconocer hallazgo, detalle, volver a comprobar, vigilancia, sesión y vinculación.
- Rehidratar el repositorio Rust desde DataStore al arrancar, si Hallazgos u `ObtenerResumen` deben ver la última revisión tras un cierre.
- El `ViewModel` de Inicio aún guarda el mensaje de la excepción; la pantalla muestra `error_revision`.

## Documentación aún no escrita

Falta `docs/diseno/pantallas/` para P01–P04 y P06–P13. También faltan, según el índice del prompt: `accesibilidad.md`, `contenido-y-tono.md`, `flujos-de-usuario.md`, `interacciones.md`, `revision-heuristica.md` y `docs/calidad/trazabilidad.md`.

## Decisiones que el código deja abiertas

- Contacto de ayuda de P11: no hay valor configurado.
- Servicio que validará credenciales corporativas de P04: no hay adaptador, ni siquiera el falso de desarrollo que pide la ficha.
- Tenant y canal de organización para habilitar `gestionadaRelease`.
- Tabla de señales de posible software espía.
