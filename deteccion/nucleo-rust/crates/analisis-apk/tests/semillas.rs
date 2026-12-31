//! Escribe semillas de fuzzing. Solo lo usa `fuzz/preparar-semillas.sh`.
#![allow(clippy::unwrap_used, clippy::indexing_slicing)]

mod generador;

use generador::*;

#[test]
#[ignore = "escribe archivos: lo pide el script de fuzzing"]
#[allow(clippy::disallowed_methods)]
fn escribir_semillas() {
    let carpeta = std::path::PathBuf::from(std::env::var_os("SEMILLAS").unwrap());
    let m = manifiesto("pe.ejemplo.app").bytes();
    let codigo = dex(
        &[("Landroid/telephony/SmsManager;", "sendTextMessage", "V")],
        &["dalvik.system.DexClassLoader"],
    );
    let dos = dex_041(
        &[("Ljava/lang/reflect/Method;", "invoke", "L")],
        &[("Ldalvik/system/PathClassLoader;", "<init>", "V")],
    );
    let completo = Zip {
        entradas: vec![
            entrada("AndroidManifest.xml", m.clone()).comprimida(),
            Entrada {
                descriptor: true,
                ..entrada("classes.dex", codigo.clone())
            },
            entrada(
                "assets/a",
                zip(vec![entrada("AndroidManifest.xml", m.clone())]),
            ),
        ],
        firma: vec![(0x7109_871a, vec![1; 20])],
        comentario: b"fin".to_vec(),
    }
    .bytes();
    std::fs::write(carpeta.join("apk/completo"), &completo).unwrap();
    for (nombre, donde, datos) in [
        ("manifiesto", 0, m),
        ("codigo", 1, codigo),
        ("codigo_041", 1, dos),
        ("incrustado", 2, completo),
    ] {
        let mut bytes = vec![donde];
        bytes.extend(datos);
        std::fs::write(carpeta.join("apk_dentro").join(nombre), bytes).unwrap();
    }
}
