# Reglas de `deteccion/`

- Escribe solo en `deteccion/` y `.github/workflows/deteccion.yml`. Lo que haga falta fuera se anota en `docs/integracion.md`.
- Una fase a la vez. No empieces la siguiente sin aprobación. Sin merge, rebase, PR ni force push.
- `dominio` no depende de nada. `aplicacion` define los puertos y el contrato. Los demás crates los implementan. Sin carpetas `utils` ni `helpers`.
- Una señal vale presente, ausente o no comprobable. Lo no comprobable nunca cuenta como seguro ni reduce la gravedad.
- Las condiciones no admiten negación. Solo `salvo` descarta una regla, y solo si está comprobado. Una regla con un `salvo` sin comprobar no sustituye a otras, y ninguna oculta a otra más grave, más prudente o de espionaje.
- `software_espia` exige al menos dos accesos sensibles distintos. El origen, los rasgos y los cambios no cuentan. Solo un hallazgo con esa clasificación abre la pantalla P11.
- No inventes certificados, hashes ni paquetes. Sin malware real, ni siquiera de prueba. Sin código GPL, AGPL ni de MVT.
- Los errores y registros no repiten nombres de apps ni contenido recibido. El inventario no sale del teléfono.
- YAML solo al compilar (`reglas/compilador`). El teléfono valida el paquete compilado otra vez.
- Sin `unsafe`, `unwrap` ni `expect` fuera de pruebas.
- Nunca escribas que el motor garantiza un teléfono limpio. Separa lo que existe de lo planeado.

Desde `nucleo-rust/`:

```sh
cargo fmt --all --check
cargo clippy --workspace --all-targets --all-features -- -D warnings
cargo test --workspace --all-features
cargo deny check
cargo run -p cli -- catalogo ../reglas > ../docs/catalogo-de-reglas.md
```
