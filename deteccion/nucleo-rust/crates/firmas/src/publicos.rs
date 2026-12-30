//! Certificados de prueba de Android. Su clave privada es pública: cualquiera puede firmar con ellos.
//!
//! Fuente: AOSP, `platform/build`, carpeta `target/product/security`, commit
//! `045a3d6a3e359633a14853a5a5e1e4f2a11cbdae`, consultado el 2026-12-26. Son las huellas de sus
//! `*.x509.pem`. El certificado de depuración de Android Studio no figura: cada equipo genera el suyo.

use dominio::{HuellaSha1, HuellaSha256};

/// SHA-1, para comparar con la fuente externa, y SHA-256, para las tiendas.
const DE_PRUEBA: [(&str, &str); 9] = [
    // testkey
    (
        "61ed377e85d386a8dfee6b864bd85b0bfaa5af81",
        "a40da80a59d170caa950cf15c18c454d47a39b26989d8b640ecd745ba71bf5dc",
    ),
    // platform
    (
        "27196e386b875e76adf700e7ea84e4c6eee33dfa",
        "c8a2e9bccf597c2fb6dc66bee293fc13f2fc47ec77bc6b2b0d52c11f51192ab8",
    ),
    // media
    (
        "b79df4a82e90b57ea76525ab7037ab238a42f5d3",
        "465983f7791f2abeb43ea2cbdc7f21a8260b72bc08a55c839fc1a43bc741a81e",
    ),
    // shared
    (
        "5b368cff2da2686996bc95eac190eaa4f5630fe5",
        "28bbfe4a7b97e74681dc55c2fbb6ccb8d6c74963733f6af6ae74d8c3a6e879fd",
    ),
    // networkstack
    (
        "7c8bdabd21f953a1b18ccbe7b91393d9fdf94830",
        "e1dbadce60dc080d15b58a014b0dcf9400e24de23fa00b287a5a982bfebda2ee",
    ),
    // nfc
    (
        "2cdc0be9a0b9ec3d4a0d3a958023a770ba5a0a6d",
        "fae9122a8721d6e2a196d2224dffcf773c9127e2bb956cbddb40b009192ffdfd",
    ),
    // sdk_sandbox
    (
        "74847689bd67577964ae628af2301acf8910b499",
        "abf21f9e2af1d881cc673fddcefa6ed9c269a437bd64b279cf45844cfd589126",
    ),
    // bluetooth
    (
        "dc0605cdd6552d84481d8fcce4a8d28e294e570b",
        "a6ccc500ff0e7421200eb66a7fe174ef1b00e52ca91727070cbedf061ff76c35",
    ),
    // cts_uicc_2021
    (
        "0697713921e865d01c45c4a88d457a9d96f43927",
        "ce7b2b47ae2b7552c8f92cc29124279883041fb623a5f194a82c9bf15d492aa0",
    ),
];

pub(crate) fn es_publico(huella: &HuellaSha1) -> bool {
    let huella = huella.to_string();
    DE_PRUEBA.iter().any(|(sha1, _)| *sha1 == huella)
}

pub(crate) fn es_publico_sha256(huella: &HuellaSha256) -> bool {
    let huella = huella.to_string();
    DE_PRUEBA.iter().any(|(_, sha256)| *sha256 == huella)
}

#[cfg(test)]
mod tests {
    use super::{DE_PRUEBA, es_publico, es_publico_sha256};
    use dominio::{HuellaSha1, HuellaSha256};

    #[test]
    fn reconoce_los_certificados_de_prueba() {
        for (sha1, sha256) in DE_PRUEBA {
            assert!(es_publico(&HuellaSha1::desde_hex(sha1).unwrap()));
            assert!(es_publico_sha256(&HuellaSha256::desde_hex(sha256).unwrap()));
        }
        assert!(!es_publico(
            &HuellaSha1::desde_hex(&"a".repeat(40)).unwrap()
        ));
        assert!(!es_publico_sha256(
            &HuellaSha256::desde_hex(&"a".repeat(64)).unwrap()
        ));
    }
}
