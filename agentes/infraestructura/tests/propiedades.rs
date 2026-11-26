//! Propiedades de la red vial (1000 casos de `proptest` cada una).
mod comun;
use agente_infraestructura::{CausaDePeso, Cierre, RedVial};
use comun::{mapa, ruta_para};
use lima_contratos::{AristaId, Emisor, MapaDeLima, NodoId, TipoUnidad};
use petgraph::algo::astar;
use petgraph::graph::UnGraph;
use proptest::prelude::*;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Debug, Clone)]
enum Operacion {
    Cerrar(u32, Option<f64>),
    Reabrir(u32),
    Recargar(u32, bool, f64),
    Avanzar(f64),
}

fn operacion() -> impl Strategy<Value = Operacion> {
    let arista = 0u32..20; // el mapa de ejemplo tiene 17: las últimas no existen
    prop_oneof![
        (arista.clone(), prop::option::of(1.0f64..120.0)).prop_map(|(a, d)| Operacion::Cerrar(a, d)),
        arista.clone().prop_map(Operacion::Reabrir),
        (arista, any::<bool>(), 1.0f64..6.0).prop_map(|(a, trafico, f)| Operacion::Recargar(a, trafico, f)),
        (0.0f64..60.0).prop_map(Operacion::Avanzar),
    ]
}

fn cierre(vence_s: Option<f64>) -> Cierre {
    Cierre { emisor: Some(Emisor::Distrito), motivo: "propiedad".into(), vence_s }
}

/// Costo de la ruta más rápida usando solo las aristas que `pasa` acepta (oráculo de petgraph).
fn oraculo(mapa: &MapaDeLima, pasa: impl Fn(AristaId) -> bool, de: u32, a: u32) -> Option<f64> {
    let mut grafo = UnGraph::<u32, f64>::new_undirected();
    let indices: BTreeMap<u32, _> = mapa.nodos.iter().map(|n| (n.id.0, grafo.add_node(n.id.0))).collect();
    for x in mapa.aristas.iter().filter(|x| pasa(x.id)) {
        grafo.add_edge(indices[&x.u.0], indices[&x.v.0], x.costo_s());
    }
    astar(&grafo, indices[&de], |n| n == indices[&a], |e| *e.weight(), |_| 0.0).map(|(costo, _)| costo)
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(1000))]

    /// Ninguna secuencia de cierres, reaperturas y recargos cambia los índices, los extremos ni
    /// el peso base; y al quitar todo, cada calle vuelve a su peso original.
    #[test]
    fn el_grafo_es_estable_y_el_peso_base_nunca_se_pierde(ops in prop::collection::vec(operacion(), 0..60)) {
        let mapa = mapa();
        let mut red = RedVial::desde_mapa(&mapa);
        let original = red.instantanea();
        let mut modelo: BTreeSet<u32> = BTreeSet::new();
        let mut reloj = 0.0;
        for op in ops {
            match op {
                Operacion::Cerrar(a, duracion) => {
                    if red.cerrar(AristaId(a), cierre(duracion.map(|d| reloj + d))).is_ok() { modelo.insert(a); }
                }
                Operacion::Reabrir(a) => {
                    prop_assert_eq!(red.reabrir(AristaId(a)).is_ok(), modelo.remove(&a));
                }
                Operacion::Recargar(a, trafico, factor) => {
                    let causa = if trafico { CausaDePeso::Trafico } else { CausaDePeso::Inundacion };
                    prop_assert_eq!(red.ajustar_peso(AristaId(a), causa, factor).is_ok(), (a as usize) < mapa.aristas.len());
                }
                Operacion::Avanzar(dt) => {
                    reloj += dt;
                    for vencida in red.vencidas(reloj) {
                        prop_assert!(red.reabrir(vencida).is_ok());
                        modelo.remove(&vencida.0);
                    }
                }
            }
            let foto = red.instantanea();
            prop_assert_eq!(foto.len(), original.len());
            for (ahora, antes) in foto.iter().zip(&original) {
                prop_assert_eq!((ahora.arista, ahora.extremos), (antes.arista, antes.extremos));
                prop_assert_eq!(red.calle(ahora.arista).unwrap().peso_base_s(), antes.peso_s);
                prop_assert!(ahora.peso_s >= antes.peso_s);
            }
            let cerradas: BTreeSet<u32> = red.cerradas().iter().map(|a| a.0).collect();
            prop_assert_eq!(&cerradas, &modelo);
        }
        for a in &mapa.aristas {
            let _ = red.reabrir(a.id);
            red.ajustar_peso(a.id, CausaDePeso::Trafico, 1.0).unwrap();
            red.ajustar_peso(a.id, CausaDePeso::Inundacion, 1.0).unwrap();
        }
        prop_assert_eq!(red.instantanea(), original);
    }

    /// Con cierres al azar: policía y serenazgo nunca usan una calle cerrada (su costo es el del
    /// oráculo sin esas calles); ambulancias y bomberos llegan como si no hubiera cierres.
    #[test]
    fn los_cierres_valen_para_todos_menos_ambulancias_y_bomberos(
        cerradas in prop::collection::btree_set(0u32..17, 0..12), de in 0u32..12, a in 0u32..12,
    ) {
        let mapa = mapa();
        let mut red = RedVial::desde_mapa(&mapa);
        for &c in &cerradas { red.cerrar(AristaId(c), cierre(None)).unwrap(); }
        let abierto = oraculo(&mapa, |_| true, de, a);
        let sin_cerradas = oraculo(&mapa, |x| !cerradas.contains(&x.0), de, a);
        for tipo in [TipoUnidad::Policia, TipoUnidad::Serenazgo] {
            let ruta = ruta_para(&red, tipo, NodoId(de), NodoId(a));
            prop_assert_eq!(ruta.as_ref().map(|r| r.costo_s), sin_cerradas);
            for par in ruta.iter().flat_map(|r| r.nodos.windows(2)) {
                let une = |x: &&lima_contratos::mapa::Arista| (x.u, x.v) == (par[0], par[1]) || (x.u, x.v) == (par[1], par[0]);
                prop_assert!(mapa.aristas.iter().filter(une).any(|x| !cerradas.contains(&x.id.0)));
            }
        }
        for tipo in [TipoUnidad::Ambulancia, TipoUnidad::Bomberos] {
            prop_assert_eq!(ruta_para(&red, tipo, NodoId(de), NodoId(a)).map(|r| r.costo_s), abierto);
        }
    }
}
