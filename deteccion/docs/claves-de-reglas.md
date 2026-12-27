# Claves de las reglas

**Hoy no existe ninguna clave de producción.** Este es el procedimiento para crearla, usarla, cambiarla y responder a una fuga. Falta que lo apruebe Seguridad.

La clave privada **nunca** está en el repositorio, en el CI, en un secreto de GitHub ni en un equipo de desarrollo. En el repositorio solo va la pública. Las pruebas del CI crean sus propias claves en cada ejecución y las borran.

## Custodia

- Se guarda en un HSM o en un servicio de claves de la empresa que admita Ed25519 y no permita exportarla. Si no hay, en un equipo sin red con la clave cifrada.
- Firmar exige dos personas: una prepara el paquete y otra lo revisa y firma. Ninguna puede hacer ambas cosas.
- Queda registro de quién firmó, cuándo, qué versión y qué SHA-256.
- Hay una copia cifrada en otro lugar, con su acceso repartido, y se prueba una vez al año.
- La persona responsable y su sustituto están **por nombrar**.

## Crear la clave

En el equipo de firma. Con OpenSSL 3:

```sh
openssl genpkey -algorithm ed25519 -aes256 -out reglas.pem
openssl pkey -in reglas.pem -pubout -outform DER | tail -c 32 > reglas.pub
openssl dgst -sha256 reglas.pub
```

Se añade `reglas.pub` a `CLAVES_DE_PRODUCCION` en `crates/firmas/src/firma.rs`. Dos personas comparan su huella por un canal distinto. Se publica en una versión de la app **antes** de firmar el primer paquete.

## Firmar un paquete

1. El CI pasa con las reglas nuevas. La versión sube en uno.
2. Quien prepara genera el paquete y el mensaje:

   ```sh
   qhawak-lab compilar ../reglas 2 publicacion reglas.json
   qhawak-lab indicadores ../firmas 2 indicadores.json
   qhawak-lab empaquetar reglas.json indicadores.json 2026-12-26 2027-03-26 2.paquete
   qhawak-lab mensaje 2.paquete 1.paquete 2.mensaje
   ```

   El segundo argumento es **el paquete anterior: el de versión más alta que la app publicada acepta**, entre el incluido en ella y los firmados con una clave que siga valiendo para esa versión. La herramienta se niega si el nuevo no es el siguiente.

3. Quien firma repite el paso 2 desde el mismo commit y comprueba que obtiene los mismos bytes y que el paquete anterior es el que dice el registro: la herramienta compara con el que se le da. Después firma:

   ```sh
   openssl pkeyutl -sign -rawin -inkey reglas.pem -in 2.mensaje -out 2.firma
   qhawak-lab sellar 2.paquete 1.paquete reglas.pub 2.firma 2.firmado
   ```

`sellar` se niega si la firma no corresponde y repite la comprobación de la versión. Se propone un vencimiento de 90 días y publicar cada 60.

## Saltarse una versión

Solo si hay un motivo. Para salir de una versión demasiado alta no hace falta. Lo aprueban dos personas, cada una con su propia clave Ed25519:

```sh
qhawak-lab excepcion 5.paquete 3.firmado 5.excepcion
openssl pkeyutl -sign -rawin -inkey persona.pem -in 5.excepcion -out persona.firma
qhawak-lab mensaje 5.paquete 3.firmado 5.mensaje ana.pub ana.firma luz.pub luz.firma
```

`sellar` pide las mismas dos al final. Cada aprobación vale solo para esos dos paquetes. Nunca permiten repetir una versión ni bajarla. Sus claves públicas van en `APROBADORES_DE_SALTOS`, en `crates/firmas/src/salto.rs`. **Hoy está vacía, así que no hay excepciones** hasta que Seguridad nombre a esas personas.

## Si se firmó una versión demasiado alta

Los teléfonos que la instalaron rechazan las siguientes. Se sale con una actualización de la app, de una de estas dos formas:

Ejemplo: la última buena es la 3 y se firmó la 900.

| Forma | Qué lleva la app nueva | Qué se firma después | Paquete anterior que se da |
| --- | --- | --- | --- |
| Paquete incluido mayor | El incluido, con la versión 901. No necesita firma | La 902 | El incluido 901 |
| Rotación | Una clave nueva, y la anterior con `hasta_version: 3` | La 4, con la clave nueva | El 3 |

La rotación es la única salida si la versión era la máxima posible. En las dos, el registro anota que la 900 queda anulada, para que nadie la dé como anterior.

Quien no actualice sigue con el paquete alto, que es válido, pero no recibe otros. Hay que retirarlo de donde se publique. Las dos formas se prueban en `se_sale_de_una_version_demasiado_alta` y, con la herramienta, en `probar-firma.sh`.

## Rotación

Cada dos años, o si cambia quien la custodia.

1. Crear la clave nueva.
2. Publicar una versión de la app con las dos: la nueva sin límite y la anterior con `hasta_version` igual a la última versión que firmó.
3. Firmar con la nueva. Las apps sin actualizar siguen con su último paquete y avisan cuando venza.
4. Retirar la anterior cuando el paquete incluido en la app ya sea más nuevo que ese límite. Después, destruirla y anotarlo.

## Si se filtra

Tratarlo como un incidente grave: quien tenga la clave puede quitar reglas y ocultar una app maliciosa a cualquiera que reciba su paquete.

1. **Dejar de distribuir paquetes** y conservar los registros.
2. **Publicar cuanto antes una versión de la app sin esa clave**, con una nueva y con el paquete bueno más reciente incluido. Quitarla del todo, no limitarla: con un límite, el atacante aún podría firmar versiones por debajo de él.
3. Al actualizar, la app descarta el paquete guardado con esa clave y su marca, y usa el incluido.
4. Avisar de que **quien no actualice sigue expuesto**. No hay forma de revocarla a distancia.
5. Revisar qué paquetes se firmaron y compararlos con el registro.
6. Averiguar cómo salió antes de firmar con la nueva.

Si solo se pierde, sin sospecha de robo, basta con rotarla.

## Comprobado

`probar-firma.sh` recorre en el CI, con OpenSSL y claves de usar y tirar, la firma, el rechazo, los saltos de versión, la rotación y la vuelta atrás. Nada se ha probado con un HSM ni con una clave real.
