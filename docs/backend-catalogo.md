# Catálogo de solo lectura para herramientas internas

La APK clasifica localmente. El servicio auxiliar expone únicamente el catálogo de
nombres de paquete de la revisión compilada: el Rust del proyecto lo exporta y el
servicio lo valida antes de arrancar. No identifica teléfonos, recibe listados de
aplicaciones, registra rutas de petición ni requiere cambios en el manifiesto Android.

## Ejecutar

En la raíz, con la cadena Rust del proyecto y Python 3.10 o posterior:

```sh
cargo run --quiet --locked --manifest-path native/Cargo.toml --example exportar_catalogo > /tmp/qhawak-catalogo.tsv
python3 backend/catalogo.py exportar --tsv /tmp/qhawak-catalogo.tsv
python3 backend/catalogo.py servir --tsv /tmp/qhawak-catalogo.tsv --puerto 8080
# Desde otra terminal:
curl -i http://127.0.0.1:8080/v1/catalogo
```

- `GET /healthz`: disponibilidad del proceso después de cargar un catálogo válido.
- `GET /v1/catalogo`: `esquema`, `revision` de contenido y lista de `entradas`. Cada entrada incluye
  `paquete`, `categoria`, `producto` y `fuente`. El valor de `revision` no autentica el origen.
- `HEAD` usa las mismas cabeceras sin cuerpo. `If-None-Match` permite reutilizar una
  respuesta intacta. La validación del catálogo rechaza categorías fuera del contrato,
  entradas duplicadas o desordenadas, campos defectuosos y fuentes no HTTPS.

La coincidencia de un paquete solo indica que el identificador está en el catálogo.
No verifica el editor, no identifica malware y no sustituye al análisis del perfil.
El catálogo exportado es para herramientas internas, no para reemplazar en caliente
el de la APK. La revisión cambia cuando cambian sus entradas.

## Verificación y distribución

```sh
python3 -m unittest discover -s backend -v
```

CI compila el exportador con la misma configuración del motor, genera TSV y JSON
y los deja como artefacto separado para revisión. El servicio solo escucha en
loopback y no es un servidor de producción. Para ofrecerlo fuera de ese entorno
hacen falta HTTPS, autenticación corporativa y una revisión de su exposición. No
habilitar el envío de inventario ni integrar proveedores de reputación desde la
app sin una decisión separada sobre datos, autorizaciones y seguridad.

## Revisar cambios entre dos compilaciones

Guarda el `catalogo.tsv` de cada artefacto de GitHub Actions que quieras revisar.
No apunta implícitamente a `main`, no descarga nada y no usa inventarios:

```sh
python3 -m backend.comparar_catalogos --anterior version-anterior/catalogo.tsv --nuevo version-nueva/catalogo.tsv
```

Compara por paquete exacto y muestra ambas revisiones, altas, bajas y los campos
editados. El JSON es determinista; no cambia la APK ni su catálogo. Con
`--fallar-si-cambia`, el comando imprime el mismo informe y sale con 1 si detecta
diferencias; una entrada inválida da 2 sin informe. Sin esa opción, toda
comparación válida sale con 0.
