//! Un paquete firmado con la clave de prueba nunca provoca un pánico, y sin firma válida no se acepta nada.
//!
//! El primer byte elige: abrir los bytes tal cual, o firmarlos antes para llegar a lo que hay detrás de la firma.
#![no_main]
use aplicacion::VerificadorPaquetes;
use aplicacion::contrato::{escribir_marca, leer_marca};
use ed25519_dalek::{Signer, SigningKey};
use firmas::{Clave, ClavesDeConfianza, Verificador, escribir_paquete, huella, mensaje, sellar};
use libfuzzer_sys::fuzz_target;

fuzz_target!(|bytes: &[u8]| {
    let Some((modo, resto)) = bytes.split_first() else {
        return;
    };
    if let Ok(marca) = leer_marca(resto) {
        assert_eq!(escribir_marca(&marca).unwrap(), resto);
    }
    // Pública y solo para esta prueba.
    let clave = SigningKey::from_bytes(&[7; 32]);
    let publica = clave.verifying_key().to_bytes();
    let claves = [Clave {
        publica,
        hasta_version: Some(1000),
    }];
    let verificador = Verificador {
        incluido: resto,
        huella: huella(b""),
        claves: ClavesDeConfianza::nuevas(&claves).unwrap(),
    };
    assert!(resto.is_empty() || verificador.incluido().is_err());
    if modo & 1 == 0 {
        assert!(verificador.abrir_firmado(resto).is_err());
        return;
    }
    let firma = clave.sign(&mensaje(resto)).to_bytes();
    let Ok(sellado) = sellar(resto, publica, firma) else {
        return;
    };
    match verificador.abrir_firmado(&sellado) {
        Ok(abierto) => {
            assert!(abierto.paquete.version <= 1000);
            assert_eq!(escribir_paquete(&abierto.paquete).unwrap(), resto);
        }
        Err(error) => assert_eq!(error, aplicacion::ErrorPaquete::ClaveRetirada),
    }
});
