# S07 · Diseño

**En breve.** Las evasiones viven en el YAML de cada regla y no viajan al teléfono. Los avisos sobre Qhawak son una función pura del dominio, con los datos que lee Kotlin.

## Evasiones

```yaml
evasiones:
  - nombre: instalada por ADB en Android 11 a 13
    senales: [...]            # igual que en las pruebas
    resultado: incompleto     # detecta | incompleto | no_detecta
    la_ve: [ACC-02]           # otras reglas que se cumplen con las mismas señales
    comprobada: documentacion # emulador | documentacion | razonada
    nota: Android no guarda quién la instaló.
```

`senales` admite aquí cualquier señal de apps, porque otra regla puede necesitarla. Las que no se nombran cuentan como ausentes. El compilador evalúa primero la regla sola y, cuando ya tiene el conjunto, cada `la_ve`. Como los casos de prueba, se quitan del paquete compilado.

## Icono retirado

`RegistroApp` guarda el último día en que la app se vio con icono. Sale en el informe como `icono_retirado`, con su fecha. Aceptar los cambios lo borra. Una app desactivada en Ajustes también pierde el icono: ahí no se dice. No es una señal: ninguna regla puede usarlo todavía.

## Avisos

```rust
pub enum AvisoPropio { FirmaDistinta, Depuracion, AccesibilidadAjena, DatosDanados, VentanaTapada }
pub struct ObservacionPropia {
    pub paquete: Paquete,
    pub certificados: Lectura<BTreeSet<HuellaSha256>>,
    pub depurable: Valor,
    pub depurador: Valor,
    pub accesibilidad_en_marcha: Lectura<BTreeSet<Paquete>>,
    pub accesibilidad_autorizada: Lectura<BTreeSet<Paquete>>,
    pub ventana_tapada: Valor,
    /// Un valor por almacén: línea base, casos y análisis guardados.
    pub datos_danados: Vec<Valor>,
}
impl ObservacionPropia {
    pub fn avisos(&self, oficial: Option<&HuellaSha256>) -> Vec<(AvisoPropio, Valor)>;
    pub fn con_accesibilidad(&self) -> BTreeSet<&Paquete>;   // para nombrarlas junto al aviso
}
```

| Aviso | Presente | No comprobable |
| --- | --- | --- |
| Firma distinta | El firmante de hoy no es el oficial | Sin huella oficial, o firma ilegible |
| Depuración | La app es depurable o hay un depurador | Falta uno de los dos datos y el otro es ausente |
| Accesibilidad ajena | Hay un servicio en marcha o autorizado de otra app | Falta una de las dos listas y la otra no muestra ninguna |
| Datos dañados | Algún almacén no se pudo validar | Alguno no se pudo leer y el resto está bien |
| Ventana tapada | El toque dice que lo estaba, entera o en parte | Sin toque, o con accesibilidad ajena presente o no comprobable |

La huella oficial se pasa al compilar la app. Hoy no existe: falta la clave de publicación.

`observarQhawak`, en Kotlin, lee esos datos. **No hay todavía un documento JSON** que los lleve a Rust: se decide con la frontera nativa, en S13. `Debug` no muestra paquetes.

## Una app que cambia mientras se lee

`LectorDeApp` compara versión e instante de actualización al empezar y al acabar. Si cambiaron, repite una vez. Si vuelven a cambiar, conserva los accesos que vio y deja en duda todo lo demás, también lo que la tranquilizaría. `analizar_app` recibe además la instalación que vieron las señales y no abre otra.

## Límites de recursos

| Parámetro | Valor |
| --- | --- |
| Evasiones por regla | Las de `LISTA`: 32 |
| Apps nombradas en un aviso | Las instaladas; la interfaz decide cuántas muestra |

## Alternativas descartadas

| Alternativa | Motivo |
| --- | --- |
| Bloquear la app si hay un aviso | Un lector de pantalla dejaría sin protección a quien más la necesita |
| Escribir las evasiones solo en un documento | Nadie notaría que dejaron de ser verdad |
| Convertir el icono retirado en una señal | Una regla nueva exige medir antes sus falsos positivos |
| Firmar los datos locales con una clave del teléfono | Vive en la app, que es quien tiene el almacén de claves. Queda anotado para la integración |
