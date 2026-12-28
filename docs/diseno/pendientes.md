# Pendientes de diseño

Lista de lo que el prompt maestro pide y el código de la fase 2 todavía no tiene. Las pantallas actuales son provisionales (`AGENTS.md`).

## Pantallas P01–P13

Ninguna ficha de la sección 8 está implementada. No hay módulos `bienvenida`, `sesion` ni `organizacion`. No hay archivos `docs/diseno/pantallas/PNN-nombre.md`.

| ID | Pantalla | Referencia | Estado en el código |
| --- | --- | --- | --- |
| P01 | Splash | `docs/diseno/referencia/pantallas/01-splash.png` | La app abre `MainActivity` en Inicio. No usa la API SplashScreen. |
| P02 | Bienvenida | `docs/diseno/referencia/pantallas/02-bienvenida-1.png` | No hay ruta. `PreferenciasLocales.bienvenidaVista` existe y no se lee. |
| P03 | Versión gestionada | `docs/diseno/referencia/pantallas/03-bienvenida-gestionada.png` | No hay ruta. Solo aplica a `gestionada`. |
| P04 | Inicio de sesión | `docs/diseno/referencia/pantallas/04-inicio-sesion.png` | No hay ruta ni adaptador de identidad. |
| P05 | Inicio | `docs/diseno/referencia/pantallas/05-inicio.png` | Sustituida por `InicioProvisionalPantalla`. Hay revisión real y resumen parcial. |
| P06 | Hallazgos | `docs/diseno/referencia/pantallas/06-hallazgos.png` | Sustituida por `HallazgosProvisionalPantalla`, sin lista. |
| P07 | Apps y accesos | `docs/diseno/referencia/pantallas/07-apps-accesos.png` | Sustituida por `AccesosProvisionalPantalla`, sin categorías. |
| P08 | Ajustes | `docs/diseno/referencia/pantallas/08-ajustes.png` | Sustituida por `AjustesProvisionalPantalla`, sin filas. |
| P09 | Detalle del hallazgo | `docs/diseno/referencia/pantallas/09-detalle-hallazgo.png` | No hay ruta. |
| P10 | Guía para resolver | `docs/diseno/referencia/pantallas/10-guia-resolver.png` | No hay ruta. `AjustesSistema.kt` ya resuelve intents de Ajustes y ninguna pantalla los usa. |
| P11 | Alerta de software espía | `docs/diseno/referencia/pantallas/11-alerta-software-espia.png` | No hay ruta. `abre_alerta_espia` permanece en `false`. `AGENTS.md` pide no abrir P11 hasta aprobar la tabla de señales. |
| P12 | Mi organización | `docs/diseno/referencia/pantallas/12-mi-organizacion.png` | No hay ruta. Solo `gestionada`. |
| P13 | Vincular con mi organización | `docs/diseno/referencia/pantallas/13-vincular-codigo-qr.png` | No hay ruta. La app no genera códigos. |

## Destinos sin diseño

El prompt pide declarar la ruta, mostrar una pantalla provisional con título y botón atrás, y anotarlos aquí. El código declara `Rutas.PROVISIONAL = "provisional/{titulo}"` en `android/core/navegacion/src/main/java/pe/qapaq/qhawak/core/navegacion/Rutas.kt`. `MainActivity` no registra esa ruta y ninguna pantalla navega hacia ella.

| Destino | Origen previsto | Estado |
| --- | --- | --- |
| Centro de avisos (campana) | P05, P06, P07, P08 | Sin campana, sin ruta, sin pantalla provisional. |
| Lista de apps por categoría | Filas de P07 | Sin ruta. P07 no existe. |
| Ajustes → Avisos | P08 | Sin ruta. |
| Ajustes → Apps reconocidas | P08 | Sin ruta. |
| Ajustes → Privacidad | P08 | Sin ruta. |
| Ajustes → Acerca de | P08 | Sin ruta. |
| Ayuda de inicio de sesión | Enlace de P04 | Sin ruta. P04 no existe. |
| Ver más recomendaciones | P11 | Sin ruta. P11 no existe. |

## Sistema de diseño incompleto respecto al uso real

Estos puntos no bloquean la fase 2, pero las pantallas futuras los van a necesitar. El detalle de cada componente está en [sistema-de-diseno.md](sistema-de-diseno.md).

- Familia de iconos de línea. Hoy no hay iconos en `core/diseno`.
- Escudo oficial de Qapaq Qhawak. El lanzador usa `ic_qhawak.xml` provisional.
- Ilustraciones de P01, P02, P03 y P13 como `VectorDrawable`.
- Logo de Microsoft para el botón de Entra ID, cuando exista P04.
- Aplicar `TipoQhawak` en los `Text` de componentes y pantallas.
- Fondo `barraNavegacion`, iconos de pestaña y área táctil explícita de 48 dp.
- Icono y texto de gravedad en `TarjetaEstado`.
- Pulsación de fila completa en `FilaNavegable` y `FilaInterruptor`.
- `PestanasSubrayadas` con subrayado y toque.
- `CampoTexto` con tokens de superficie de campo, iconos y visibilidad de contraseña.
- Movimiento de 150–300 ms y respeto de «quitar animaciones».
- Uso de `fondoAlerta` en P11. `FLAG_SECURE` se activa al entrar en P04, P11 y P13.

## Navegación y flujo de entrada

- Decidir el destino inicial según primera vez, variante y sesión (sección 7 del prompt). Hoy el destino inicial es siempre Inicio.
- Ocultar la barra inferior en splash, bienvenida, sesión, detalle, guía, alerta, organización y destinos provisionales.
- Conservar filtro y desplazamiento de Hallazgos cuando exista P06.
- Abrir el hallazgo desde un aviso del sistema. No hay notificaciones.

## Datos y casos de uso que las pantallas van a leer

- `ListarHallazgos` ya cruza el puente; falta la lista P06.
- Conteos de apps con accesos sensibles para P05 y P07.
- Reconocer hallazgo, detalle, volver a comprobar, vigilancia, sesión y vinculación.
- Rehidratar el repositorio Rust desde DataStore al arrancar, si Hallazgos u `ObtenerResumen` deben ver la última revisión tras un cierre.
- Plurales en `strings.xml` («1 hallazgo», «2 hallazgos»). Inicio usa `"%1$d hallazgos urgentes"`.

## Documentación aún no escrita

Cuando se apruebe cada pantalla: `docs/diseno/pantallas/PNN-nombre.md`. También faltan, según el índice del prompt: `accesibilidad.md`, `contenido-y-tono.md`, `flujos-de-usuario.md`, `interacciones.md`, `revision-heuristica.md` y `docs/calidad/trazabilidad.md`.

## Decisiones que el código deja abiertas

- Contacto de ayuda de P11: no hay valor configurado.
- Servicio que validará credenciales corporativas de P04: no hay adaptador, ni siquiera el falso de desarrollo que pide la ficha.
- Tenant y canal de organización para habilitar `gestionadaRelease`.
- Tabla de señales de posible software espía.
