//! Propiedades de E3 con `proptest` (1000 casos cada una): ninguna ruta policial usa una calle
//! cerrada, ni en el A* aislado ni con los dos agentes conectados por eventos.
mod comun;
use agente_infraestructura::Infraestructura;
use agente_policia::{ruta_minima, ErrorDeRuta, GrafoDeCalles, Policia, Transito};
use comun::{asignada, doctrina, mapa, patrulla, robo};
use lima_contratos::mapa::{Arista, Nodo};
use lima_contratos::{Agente, AristaId, Contexto, Emisor, Evento, MapaDeLima, Mensaje, NodoId};
use petgraph::algo::astar;
use petgraph::graph::UnGraph;
use proptest::prelude::*;
use proptest::sample::Index;
use std::collections::BTreeSet;

type AristaAlAzar = (Index, Index, f64, f64, bool);

/// Mapa al azar, sin validar: puede ser no conexo, tener aristas paralelas, lazos, calles más
/// cortas que la línea recta y calles que ya vienen cerradas.
fn mapa_al_azar() -> impl Strategy<Value = MapaDeLima> {
    let nodos = prop::collection::vec((-0.02f64..0.02, -0.02f64..0.02), 2..12);
    let velocidad = prop::sample::select(vec![30.0, 35.0, 40.0, 50.0, 60.0]);
    let arista = (any::<Index>(), any::<Index>(), 10.0f64..3000.0, velocidad, prop::bool::weighted(0.9));
    (nodos, prop::collection::vec(arista, 0..30)).prop_map(|(puntos, aristas): (Vec<(f64, f64)>, Vec<AristaAlAzar>)| {
        let n = puntos.len();
        let nodo = |(i, (dlat, dlon)): (usize, &(f64, f64))| Nodo {
            id: NodoId(i as u32),
            lat: -12.09 + dlat,
            lon: -76.98 + dlon,
            nombre: String::new(),
        };
        let arista = |(i, (u, v, largo_m, vel_kmh, abierta)): (usize, &AristaAlAzar)| Arista {
            id: AristaId(i as u32),
            u: NodoId(u.index(n) as u32),
            v: NodoId(v.index(n) as u32),
            largo_m: *largo_m,
            vel_kmh: *vel_kmh,
            abierta: *abierta,
        };
        MapaDeLima {
            nodos: puntos.iter().enumerate().map(nodo).collect(),
            aristas: aristas.iter().enumerate().map(arista).collect(),
            zonas: Vec::new(),
            clinicas: Vec::new(),
        }
    })
}

fn oraculo(mapa: &MapaDeLima, cerradas: &BTreeSet<u32>, transito: &Transito, de: NodoId, a: NodoId) -> Option<f64> {
    let mut grafo = UnGraph::<u32, f64>::new_undirected();
    let indices: Vec<_> = mapa.nodos.iter().map(|n| grafo.add_node(n.id.0)).collect();
    for x in mapa.aristas.iter().filter(|x| x.abierta && !cerradas.contains(&x.id.0)) {
        grafo.add_edge(indices[x.u.0 as usize], indices[x.v.0 as usize], x.costo_s() * transito.factor(x.id));
    }
    let meta = indices[a.0 as usize];
    astar(&grafo, indices[de.0 as usize], |n| n == meta, |e| *e.weight(), |_| 0.0).map(|(costo, _)| costo)
}

#[derive(Debug, Clone)]
enum Paso {
    Orden(u32, Option<f64>),
    Incidente(u32),
    Tick,
}

fn paso() -> impl Strategy<Value = Paso> {
    prop_oneof![
        3 => (0u32..17, prop::option::of(5.0f64..60.0)).prop_map(|(a, d)| Paso::Orden(a, d)),
        1 => (0u32..12).prop_map(Paso::Incidente),
        4 => Just(Paso::Tick),
    ]
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(1000))]

    /// Criterio del curso: 0 rutas con arista cerrada en 1000 casos, y el mismo costo que el oráculo,
    /// también con recargos de peso al azar (la heurística, calculada con los pesos base, sigue siendo admisible).
    #[test]
    fn ninguna_ruta_usa_una_arista_cerrada(
        mapa in mapa_al_azar(), cierres in prop::collection::vec(any::<Index>(), 0..15), de in any::<Index>(), a in any::<Index>(),
        recargos in prop::collection::vec((any::<Index>(), 1.0f64..6.0), 0..10),
    ) {
        let mut transito = Transito::default();
        for (r, factor) in recargos.iter().filter(|_| !mapa.aristas.is_empty()) {
            transito.ajustar(mapa.aristas[r.index(mapa.aristas.len())].id, *factor).unwrap();
        }
        let mut cerradas = BTreeSet::new();
        for c in cierres.iter().filter(|_| !mapa.aristas.is_empty()) {
            let arista = mapa.aristas[c.index(mapa.aristas.len())].id;
            transito.cerrar(arista);
            cerradas.insert(arista.0);
        }
        let (de, a) = (mapa.nodos[de.index(mapa.nodos.len())].id, mapa.nodos[a.index(mapa.nodos.len())].id);
        let grafo = GrafoDeCalles::desde_mapa(&mapa);
        match (ruta_minima(&grafo, |t| transito.costo_policial(t), de, a), oraculo(&mapa, &cerradas, &transito, de, a)) {
            (Ok(r), Some(esperado)) => {
                prop_assert!((r.ruta.costo_s - esperado).abs() <= 1e-6 * (1.0 + esperado), "{} contra {}", r.ruta.costo_s, esperado);
                prop_assert_eq!((r.ruta.nodos.first(), r.ruta.nodos.last()), (Some(&de), Some(&a)));
                let mut en = de;
                for p in &r.pasos {
                    let x = &mapa.aristas[p.arista.0 as usize];
                    prop_assert!(x.abierta && !cerradas.contains(&x.id.0), "la ruta usa la arista cerrada {}", x.id.0);
                    prop_assert!((x.u, x.v) == (en, p.hasta) || (x.v, x.u) == (en, p.hasta), "la arista no une los nodos");
                    en = p.hasta;
                }
            }
            (Err(ErrorDeRuta::SinCamino(..)), None) => {}
            (propio, esperado) => prop_assert!(false, "no coincide con el oráculo: {:?} contra {:?}", propio, esperado),
        }
    }

    /// Los dos agentes conectados solo por eventos: tras cada paso, a la patrulla no le queda por
    /// recorrer ninguna calle que Infraestructura tenga cerrada, y sin acceso no avanza.
    #[test]
    fn con_los_dos_agentes_la_patrulla_nunca_planea_pasar_por_una_calle_cerrada(pasos in prop::collection::vec(paso(), 1..60)) {
        let (mapa, doctrina) = (mapa(), doctrina());
        let mut infraestructura = Infraestructura::default();
        let mut policia = Policia::con_patrullas(&[patrulla("PAT-01", 9)]);
        let (mut reloj, mut incidentes) = (0.0, 0);
        for paso in pasos {
            let ctx = Contexto { ahora_s: reloj, mapa: &mapa, doctrina: &doctrina };
            let sobre = |evento: Evento| Mensaje { t: reloj, origen: "prueba".into(), evento };
            let de_infraestructura = match paso {
                Paso::Orden(arista, duracion_s) => {
                    let orden = Evento::OrdenCierre { arista: AristaId(arista), motivo: "p".into(), duracion_s, emisor: Emisor::Pnp };
                    infraestructura.manejar(&sobre(orden), &ctx)
                }
                Paso::Incidente(nodo) => {
                    incidentes += 1;
                    let id = format!("INC-{incidentes}");
                    policia.manejar(&sobre(robo(&id, nodo)), &ctx);
                    policia.manejar(&sobre(asignada("PAT-01", &id)), &ctx);
                    Vec::new()
                }
                Paso::Tick => {
                    reloj += 5.0;
                    let ctx = Contexto { ahora_s: reloj, mapa: &mapa, doctrina: &doctrina };
                    prop_assert_eq!(policia.al_tick(&ctx).len(), 1, "un UnidadEn por tick");
                    infraestructura.al_tick(&ctx)
                }
            };
            let ctx = Contexto { ahora_s: reloj, mapa: &mapa, doctrina: &doctrina };
            for evento in de_infraestructura {
                policia.manejar(&Mensaje { t: reloj, origen: "infraestructura".into(), evento }, &ctx);
            }
            let cerradas = infraestructura.red().map(|r| r.cerradas()).unwrap_or_default();
            let pat = policia.patrulla("PAT-01").expect("patrulla");
            let pendientes = pat.aristas_pendientes(reloj);
            prop_assert!(pendientes.iter().all(|a| !cerradas.contains(a)), "pendientes {:?}, cerradas {:?}", pendientes, cerradas);
            prop_assert!(!pat.sin_acceso() || pendientes.len() <= 1, "sin acceso solo puede terminar el tramo en curso");
        }
    }
}
