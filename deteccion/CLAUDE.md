# Reglas de `deteccion/`

- Escribe solo en `deteccion/` y `.github/workflows/deteccion.yml`. Lo que haga falta fuera se anota en `docs/integracion.md`.
- Una fase a la vez. No empieces la siguiente sin aprobación. Sin merge, rebase, PR ni force push.
- `dominio` no depende de nada. `aplicacion` define los puertos y el contrato. Los demás crates los implementan. Sin carpetas `utils` ni `helpers`.
- Una señal vale presente, ausente o no comprobable. Lo no comprobable nunca cuenta como seguro ni reduce la gravedad.
- Las condiciones no admiten negación. Solo `salvo` descarta una regla, y solo si está comprobado. Una regla con un `salvo` sin comprobar no sustituye a otras, y ninguna oculta a otra más grave, más prudente o de espionaje.
- `software_espia` exige al menos dos accesos sensibles distintos. El origen, los rasgos y los cambios no cuentan. La única excepción es ESP-01 con `identidad.espionaje_confirmado`, y ninguna otra regla puede usarla. Solo un hallazgo con esa clasificación abre la pantalla P11.
- No inventes certificados, hashes ni paquetes. Sin malware real, ni siquiera de prueba. Sin código GPL, AGPL ni de MVT.
- Los errores y registros no repiten nombres de apps ni contenido recibido. El inventario no sale del teléfono.
- Primero la especificación, después una prueba que falla y después el código. Ver `specs/README.md`. Un número de requisito nunca se reutiliza.
- Una regla nueva nace `experimental`. Pasarla a `activa` exige medir falsos positivos y aprobación. Ver `docs/medicion-de-falsos-positivos.md`.
- `firmas/tiendas.yaml` rebaja avisos: no añadas ninguna tienda sin fuente oficial y aprobación.
- `firmas/reclasificacion.yaml` también rebaja avisos: cada entrada exige motivo, fuente, fecha, paquetes y certificados concretos, y su prueba. Ante la duda, sigue avisando. Ver `docs/decisiones/0007-doble-uso.md` y `0018-app-de-quien-supervisa.md`.
- No edites `ioc.yaml` ni `watchware.yaml`. Para actualizarlos se cambia el commit, `SHA256SUMS`, `fuente.yaml` y los totales de `crates/firmas/tests/importacion.rs`, tras revisar las diferencias.
- `app.gestionada_por_mdm` excluye reglas: el recolector nunca la afirma. La lista de la empresa es solo una propuesta (0008).
- YAML solo al compilar (función `compilador` de `reglas` y `firmas`). El teléfono valida los paquetes compilados otra vez.
- La app abre las reglas solo con `motor::abrir`. `reglas::leer_paquete` y `firmas::leer_indicadores` validan la forma, no el origen. Ver `docs/decisiones/0009-paquetes-firmados.md`.
- Ninguna clave privada entra en el repositorio, ni de prueba. `docs/claves-de-reglas.md`.
- Ningún camino de respuesta empieza por desinstalar. `docs/decisiones/0010-respuesta-y-desinstalacion.md`.
- Sin `unsafe`, `unwrap` ni `expect` fuera de pruebas.
- Nunca escribas que el motor garantiza un teléfono limpio. Separa lo que existe de lo planeado.

Desde `nucleo-rust/`:

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --all-features
cargo deny check
cargo run -p cli -- compilar ../reglas 1 laboratorio target/reglas.json
cargo run -p cli -- indicadores ../firmas 1 target/indicadores.json
bash probar-firma.sh
cargo run -p cli -- catalogo ../reglas > ../docs/catalogo-de-reglas.md
```

El recolector se compila desde `recolector-android/` con JDK 17 y el SDK 35. Sin SDK local, lo hace el CI, que también lo prueba en emuladores:

```sh
./gradlew :nucleo:test :android:lintRelease :laboratorio:assembleDebug
```

- El recolector no declara permisos, no usa la red y no escribe registros. Un dato que no se pudo leer es `no_comprobable`, nunca una lista vacía.
- `laboratorio` y `app-sintetica` no se incluyen en la app.
- No aceptes licencias del SDK en nombre de nadie, tampoco en el CI.
