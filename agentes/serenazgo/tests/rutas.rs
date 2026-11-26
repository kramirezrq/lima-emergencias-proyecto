mod comun;
use agente_serenazgo::{ErrorDeSerenazgo, RutasDelDistrito, Territorio};
use comun::*;
use lima_contratos::{AristaId, NodoId};
use petgraph::{
    algo::{astar, dijkstra},
    graph::UnGraph,
};

#[test]
fn cien_pares_coinciden_con_astar_y_dijkstra_sin_el_atajo_extranjero() {
    let mapa = mapa();
    let rutas = RutasDelDistrito::nuevo(territorio());
    let mut oracle = UnGraph::<u32, f64>::new_undirected();
    let indices: Vec<_> = (0..10).map(|id| oracle.add_node(id)).collect();
    for a in mapa.aristas.iter().filter(|a| a.u.0 < 10 && a.v.0 < 10 && a.abierta) {
        oracle.add_edge(indices[a.u.0 as usize], indices[a.v.0 as usize], a.costo_s());
    }
    let mut pares = 0;
    for de in 0..10 {
        let esperado = dijkstra(&oracle, indices[de], None, |e| *e.weight());
        for a in 0..10 {
            let ruta = rutas
                .buscar(&mapa, NodoId(de as u32), NodoId(a as u32))
                .expect("consulta válida")
                .expect("conexo");
            let referencia = astar(&oracle, indices[de], |n| n == indices[a], |e| *e.weight(), |_| 0.0)
                .expect("oráculo conexo");
            assert!((ruta.costo_s - referencia.0).abs() < 1e-9, "A*: {de}->{a}");
            assert!((ruta.costo_s - esperado[&indices[a]]).abs() < 1e-9, "Dijkstra: {de}->{a}");
            assert!(ruta.nodos.iter().all(|n| n.0 < 10));
            assert_eq!(
                (ruta.nodos.first(), ruta.nodos.last()),
                (Some(&NodoId(de as u32)), Some(&NodoId(a as u32)))
            );
            pares += 1;
        }
    }
    assert_eq!(pares, 100);
}

#[test]
fn cierre_y_reapertura_cambian_el_costo_sin_mutar_el_mapa() {
    let mapa = mapa();
    let original = mapa.clone();
    let mut rutas = RutasDelDistrito::nuevo(territorio());
    let costo = |r: &RutasDelDistrito| r.buscar(&mapa, NodoId(0), NodoId(9)).unwrap().unwrap().costo_s;
    let inicial = costo(&rutas);
    rutas.cambiar_calle(AristaId(21), false);
    assert!(costo(&rutas) > inicial);
    rutas.cambiar_calle(AristaId(21), true);
    assert_eq!(costo(&rutas), inicial);
    assert_eq!(mapa, original);
}

#[test]
fn sin_ruta_no_inventa_un_camino() {
    let mut mapa = mapa();
    for a in &mut mapa.aristas {
        a.abierta = false;
    }
    let mut rutas = RutasDelDistrito::nuevo(territorio());
    assert_eq!(rutas.buscar(&mapa, NodoId(0), NodoId(1)).unwrap(), None);
    rutas.cambiar_calle(AristaId(0), true);
    assert_eq!(rutas.buscar(&mapa, NodoId(0), NodoId(1)).unwrap().unwrap().costo_s, 10.0);
}

#[test]
fn destino_fuera_del_distrito_y_territorio_vacio_se_rechazan() {
    let rutas = RutasDelDistrito::nuevo(territorio());
    assert!(matches!(
        rutas.buscar(&mapa(), NodoId(0), NodoId(10)),
        Err(ErrorDeSerenazgo::NodoNoAutorizado(10))
    ));
    assert!(Territorio::nuevo("Distrito de prueba", []).is_err());
    assert!(RutasDelDistrito::default().buscar(&mapa(), NodoId(0), NodoId(1)).is_err());
}

#[test]
fn costos_invalidos_se_rechazan_con_error_tipado() {
    for valor in [0.0, -1.0, f64::NAN, f64::INFINITY] {
        let mut mapa = mapa();
        mapa.aristas[0].vel_kmh = valor;
        assert!(matches!(
            RutasDelDistrito::nuevo(territorio()).buscar(&mapa, NodoId(0), NodoId(9)),
            Err(ErrorDeSerenazgo::CostoInvalido(0))
        ));
    }
}

#[test]
fn aristas_paralelas_cero_y_coordenadas_invalidas_no_rompen_la_busqueda() {
    let mut mapa = mapa();
    mapa.aristas.push(arista(30, 0, 9, 0.0));
    mapa.nodos[0].lat = f64::NAN;
    let rutas = RutasDelDistrito::nuevo(territorio());
    let ruta = rutas.buscar(&mapa, NodoId(0), NodoId(9)).unwrap().unwrap();
    assert_eq!((ruta.nodos, ruta.costo_s), (vec![NodoId(0), NodoId(9)], 0.0));
}

#[test]
fn orden_de_entrada_no_cambia_el_desempate() {
    let mut mapa = mapa();
    let rutas = RutasDelDistrito::nuevo(territorio());
    let antes = rutas.buscar(&mapa, NodoId(0), NodoId(9)).unwrap();
    mapa.aristas.reverse();
    mapa.nodos.reverse();
    assert_eq!(rutas.buscar(&mapa, NodoId(0), NodoId(9)).unwrap(), antes);
}
