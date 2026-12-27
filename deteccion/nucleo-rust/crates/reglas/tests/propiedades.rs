//! Propiedades del motor sobre reglas y señales generadas al azar.
#![allow(missing_docs, clippy::unwrap_used)]

use aplicacion::EvaluadorReglas;
use dominio::*;
use proptest::prelude::*;
use reglas::{
    Canal, Condicion, ConjuntoReglas, Estado, Rebaja, Regla, escribir_paquete, leer_paquete,
};

/// Pocas señales, para que las reglas coincidan a menudo.
fn senal() -> impl Strategy<Value = IdSenal> {
    prop::sample::select(vec![
        IdSenal::Capacidad(Capacidad::Accesibilidad, Nivel::Activo),
        IdSenal::Capacidad(Capacidad::Sms, Nivel::Concedido),
        IdSenal::Capacidad(Capacidad::Sms, Nivel::Declarado),
        IdSenal::Capacidad(Capacidad::Superposicion, Nivel::Concedido),
        IdSenal::Rasgo(Rasgo::SinIconoVisible),
        IdSenal::Rasgo(Rasgo::AppDelSistema),
        IdSenal::Rasgo(Rasgo::InstaladorFueraDePlay),
        IdSenal::Rasgo(Rasgo::TiendaVerificada),
        IdSenal::Identidad(Identidad::SoloPaquete),
    ])
}

fn valor() -> impl Strategy<Value = Valor> {
    prop_oneof![
        3 => Just(Lectura::Presente(())),
        2 => Just(Lectura::Ausente),
        1 => prop::sample::select(Motivo::TODOS).prop_map(Lectura::NoComprobable),
    ]
}

fn senales() -> impl Strategy<Value = Vec<(IdSenal, Valor)>> {
    prop::collection::btree_map(senal(), valor(), 1..8).prop_map(|m| m.into_iter().collect())
}

fn condicion() -> impl Strategy<Value = Condicion> {
    senal()
        .prop_map(Condicion::Senal)
        .prop_recursive(3, 20, 4, |interior| {
            let partes = prop::collection::vec(interior, 1..4);
            prop_oneof![
                partes.clone().prop_map(Condicion::Todas),
                partes.clone().prop_map(Condicion::Alguna),
                (partes, any::<prop::sample::Index>()).prop_map(|(de, i)| Condicion::AlMenos {
                    cantidad: i.index(de.len()) + 1,
                    de,
                }),
            ]
        })
}

prop_compose! {
    fn regla(numero: usize)(
        condicion in condicion(),
        salvo in prop::collection::btree_set(senal(), 0..2),
        (clasificacion, guia) in prop::sample::select(vec![
            (Clasificacion::Revisar, Guia::RevisarEnAjustes),
            (Clasificacion::Revisar, Guia::Prudente),
            (Clasificacion::SoftwareEspia, Guia::PedirAyudaAntesDeDesinstalar),
            (Clasificacion::AppDeSupervision, Guia::PedirAyudaAntesDeDesinstalar),
            (Clasificacion::TroyanoBancario, Guia::CortarConexionYLlamarAlBanco),
            (Clasificacion::VigilanciaOControlRemoto, Guia::Prudente),
        ]),
        gravedad in prop::sample::select(Gravedad::TODOS),
        confianza in prop::sample::select(Confianza::TODOS),
        sustituye in prop::collection::btree_set(0..numero.max(1), 0..2),
        rebaja in prop::option::of(Just(Gravedad::Informativa)),
    ) -> Regla {
        Regla {
            id: IdRegla::nuevo(&format!("PRU-{numero:02}")).unwrap(),
            version: 1,
            estado: Estado::Activa,
            titulo: "Regla".to_owned(),
            clasificacion,
            gravedad,
            confianza,
            guia,
            tecnicas: vec!["T1417".to_owned()],
            explicacion: "Explicación".to_owned(),
            falsos_positivos: vec!["Caso".to_owned()],
            condicion,
            salvo: salvo.into_iter().collect(),
            // Solo hacia números menores: nunca hay ciclos.
            sustituye: sustituye.into_iter().filter(|&n| n < numero)
                .map(|n| IdRegla::nuevo(&format!("PRU-{n:02}")).unwrap()).collect(),
            tienda_verificada: rebaja.map(|gravedad| Rebaja {
                titulo: "Rebajada".to_owned(),
                explicacion: "Explicación".to_owned(),
                gravedad,
            }),
            variante: None,
        }
    }
}

/// Ocho reglas válidas. Se quita o cambia lo que el validador rechazaría.
fn reglas() -> impl Strategy<Value = Vec<Regla>> {
    let estrategias: Vec<_> = (0..8usize).map(regla).collect();
    estrategias.prop_map(|mut reglas| {
        for regla in &mut reglas {
            if regla.validar().is_err() {
                regla.salvo.clear();
            }
            if regla.validar().is_err() {
                regla.tienda_verificada = None;
            }
            // Un espionaje sin respaldo pasa a supervisión, que admite la misma guía.
            if regla.validar().is_err() && regla.clasificacion == Clasificacion::SoftwareEspia {
                regla.clasificacion = Clasificacion::AppDeSupervision;
            }
            // Una coincidencia parcial solo admite «revisar».
            if regla.validar().is_err() {
                regla.clasificacion = Clasificacion::Revisar;
                regla.guia = Guia::Prudente;
            }
        }
        // Quita las sustituciones que el conjunto rechazaría.
        let originales = reglas.clone();
        for regla in &mut reglas {
            let mut sola = regla.clone();
            regla.sustituye.retain(|id| {
                let mut destino = originales.iter().find(|r| r.id == *id).unwrap().clone();
                destino.sustituye.clear();
                sola.sustituye = vec![id.clone()];
                ConjuntoReglas::nuevo(1, Canal::Laboratorio, vec![sola.clone(), destino]).is_ok()
            });
        }
        reglas
    })
}

fn reunir(lista: &[(IdSenal, Valor)]) -> Senales {
    let mut senales = Senales::default();
    for &(id, valor) in lista {
        assert!(senales.agregar(id, valor));
    }
    senales
}

const TIENDA: IdSenal = IdSenal::Rasgo(Rasgo::TiendaVerificada);

fn usa(condicion: &Condicion, senal: IdSenal) -> bool {
    match condicion {
        Condicion::Senal(id) => *id == senal,
        Condicion::Todas(de) | Condicion::Alguna(de) | Condicion::AlMenos { de, .. } => {
            de.iter().any(|c| usa(c, senal))
        }
    }
}

fn maxima(r: &ResultadoReglas) -> Option<Gravedad> {
    r.gravedad().max(r.gravedad_sin_comprobar())
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(2000))]

    /// El orden de reglas y señales no cambia el resultado ni los bytes del paquete.
    #[test]
    fn el_orden_no_influye(
        (reglas, barajadas) in reglas().prop_flat_map(|r| (Just(r.clone()), Just(r).prop_shuffle())),
        (senales, otras) in senales().prop_flat_map(|s| (Just(s.clone()), Just(s).prop_shuffle())),
    ) {
        let a = ConjuntoReglas::nuevo(1, Canal::Laboratorio, reglas).unwrap();
        let b = ConjuntoReglas::nuevo(1, Canal::Laboratorio, barajadas).unwrap();
        prop_assert_eq!(a.evaluar(Ambito::App, &reunir(&senales)), b.evaluar(Ambito::App, &reunir(&otras)));
        prop_assert_eq!(escribir_paquete(&a).unwrap(), escribir_paquete(&b).unwrap());
    }

    /// Perder una lectura nunca reduce la gravedad ni convierte el resultado en «sin coincidencias».
    #[test]
    fn lo_no_comprobable_nunca_tranquiliza(
        reglas in reglas(),
        senales in senales(),
        perdida in any::<prop::sample::Index>(),
        motivo in prop::sample::select(Motivo::TODOS),
    ) {
        let conjunto = ConjuntoReglas::nuevo(1, Canal::Laboratorio, reglas).unwrap();
        let antes = conjunto.evaluar(Ambito::App, &reunir(&senales));
        let mut menos = reunir(&senales);
        let perdida = perdida.get(&senales).0;
        menos.fijar(perdida, Lectura::NoComprobable(motivo));
        let despues = conjunto.evaluar(Ambito::App, &menos);
        prop_assert!(maxima(&despues) >= maxima(&antes), "{:?} -> {:?}", antes, despues);
        // La tienda es la excepción aprobada: la duda cuenta como si no la hubiera. Ver la propiedad siguiente.
        if let Some(guia) = antes.guia() && perdida != TIENDA {
            let nueva = despues.guia().unwrap();
            prop_assert_eq!(nueva.combinar(guia), nueva, "guía menos prudente");
        }
        if antes.veredicto() != Veredicto::SinCoincidencias {
            prop_assert_ne!(despues.veredicto(), Veredicto::SinCoincidencias);
        }
    }

    /// No saber si la tienda es de confianza da el mismo aviso que no tener tienda, salvo por decir qué faltó.
    #[test]
    fn una_tienda_dudosa_equivale_a_ninguna(
        mut reglas in reglas(),
        senales in senales(),
        motivo in prop::sample::select(Motivo::TODOS),
    ) {
        // Fuera del campo de rebaja, la tienda es una señal como las demás.
        reglas.retain(|r| r.salvo.iter().all(|&s| s != TIENDA) && !usa(&r.condicion, TIENDA));
        for r in &mut reglas { r.sustituye.clear(); }
        let conjunto = ConjuntoReglas::nuevo(1, Canal::Laboratorio, reglas).unwrap();
        let con = |valor| {
            let mut s = reunir(&senales);
            s.fijar(TIENDA, valor);
            let r = conjunto.evaluar(Ambito::App, &s);
            let resumen = |h: &Hallazgo| (h.regla.clone(), h.gravedad, h.guia, h.clasificacion, h.rebajado);
            let hallazgos: Vec<_> = r.hallazgos.iter().map(resumen).collect();
            let pendientes: Vec<_> =
                r.sin_comprobar.iter().map(|p| (p.regla.clone(), p.gravedad, p.guia)).collect();
            (hallazgos, pendientes)
        };
        prop_assert_eq!(con(Lectura::NoComprobable(motivo)), con(Lectura::Ausente));
    }

    /// Cada resultado explica sus causas con señales que de verdad están en ese estado.
    #[test]
    fn cada_resultado_se_explica(reglas in reglas(), senales in senales()) {
        let conjunto = ConjuntoReglas::nuevo(1, Canal::Laboratorio, reglas).unwrap();
        let senales = reunir(&senales);
        let r = conjunto.evaluar(Ambito::App, &senales);
        for h in &r.hallazgos {
            prop_assert!(!h.causas.is_empty());
            prop_assert!(h.causas.iter().all(|&s| senales.valor(s) == Lectura::Presente(())));
        }
        for s in &r.sin_comprobar {
            prop_assert!(!s.faltan.is_empty());
            prop_assert!(s.faltan.iter().all(|f| senales.valor(f.senal) == Lectura::NoComprobable(f.motivo)));
        }
        for e in &r.excluidas {
            prop_assert!(e.por.iter().all(|&s| senales.valor(s) == Lectura::Presente(())));
        }
    }

    /// Una regla sustituida siempre deja un hallazgo visible en su lugar.
    #[test]
    fn la_sustitucion_nunca_deja_el_resultado_vacio(reglas in reglas(), senales in senales()) {
        let senales = reunir(&senales);
        let mut sueltas = reglas.clone();
        for r in &mut sueltas { r.sustituye.clear(); }
        let con = ConjuntoReglas::nuevo(1, Canal::Laboratorio, reglas).unwrap().evaluar(Ambito::App, &senales);
        let sin = ConjuntoReglas::nuevo(1, Canal::Laboratorio, sueltas).unwrap().evaluar(Ambito::App, &senales);
        prop_assert_eq!(con.hallazgos.is_empty(), sin.hallazgos.is_empty());
        // Lo visible conserva la gravedad y la guía de lo que se oculta, y un espionaje no se vuelve genérico.
        prop_assert_eq!(con.gravedad(), sin.gravedad());
        prop_assert_eq!(con.guia(), sin.guia());
        let delicado = |r: &ResultadoReglas| r.hallazgos.iter().any(|h| matches!(
            h.clasificacion, Clasificacion::SoftwareEspia | Clasificacion::AppDeSupervision));
        prop_assert_eq!(delicado(&con), delicado(&sin));
        prop_assert_eq!(con.sin_comprobar, sin.sin_comprobar);
    }

    /// El paquete se lee igual que se escribió.
    #[test]
    fn el_paquete_ida_y_vuelta(reglas in reglas(), version in 1..u64::MAX) {
        let conjunto = ConjuntoReglas::nuevo(version, Canal::Laboratorio, reglas).unwrap();
        prop_assert_eq!(leer_paquete(&escribir_paquete(&conjunto).unwrap(), Canal::Laboratorio).unwrap(), conjunto);
    }

    /// Bytes arbitrarios no provocan pánicos.
    #[test]
    fn leer_basura_no_falla_de_forma_inesperada(bytes in prop::collection::vec(any::<u8>(), 0..2000)) {
        let _ = leer_paquete(&bytes, Canal::Laboratorio);
    }
}
