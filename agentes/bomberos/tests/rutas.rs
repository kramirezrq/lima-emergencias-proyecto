use agente_bomberos::PlanificadorBomberos;
use lima_adaptadores_grafo::{ErrorDeRuta, GrafoDeLima};
use lima_contratos::{
    mapa::{Arista, Nodo},
    puertos::PlanificadorDeRuta,
    AristaId, MapaDeLima, NodoId, Ruta,
};

fn mapa_cuatro_nodos() -> MapaDeLima {
    let coords = [(0.0, 0.0), (0.0, 0.001), (0.001, 0.0), (0.001, 0.001)];
    let nodos = coords
        .iter()
        .enumerate()
        .map(|(i, &(lat, lon))| Nodo { id: NodoId(i as u32), lat, lon, nombre: format!("N{i}") })
        .collect();
    let aristas = [(0, 1, 100.0), (1, 3, 100.0), (0, 2, 150.0), (2, 3, 200.0)]
        .iter()
        .enumerate()
        .map(|(i, &(u, v, largo_m))| Arista {
            id: AristaId(i as u32),
            u: NodoId(u),
            v: NodoId(v),
            largo_m,
            vel_kmh: 36.0,
            abierta: true,
        })
        .collect();
    MapaDeLima { nodos, aristas, zonas: vec![], clinicas: vec![] }
}

fn resolver(m: &MapaDeLima) -> Option<Ruta> {
    PlanificadorBomberos.ruta(m, NodoId(0), NodoId(3))
}

#[test]
fn caso_normal_ruta_de_20_segundos() {
    let ruta = resolver(&mapa_cuatro_nodos()).expect("debe haber camino");
    assert_eq!(ruta.nodos, vec![NodoId(0), NodoId(1), NodoId(3)]);
    assert!((ruta.costo_s - 20.0).abs() < 1e-8);
}

#[test]
fn cierre_no_desvia_a_bomberos_por_la_excepcion_del_profesor() {
    let mut m = mapa_cuatro_nodos();
    m.aristas[1].abierta = false; // Se cierra la calle 1--3
    let ruta = resolver(&m).expect("bomberos está exceptuado del cierre");
    assert_eq!(ruta.nodos, vec![NodoId(0), NodoId(1), NodoId(3)]);
    assert!((ruta.costo_s - 20.0).abs() < 1e-8);
}

#[test]
fn sin_aristas_al_destino_devuelve_none() {
    let mut m = mapa_cuatro_nodos();
    m.aristas.retain(|a| a.u != NodoId(3) && a.v != NodoId(3));
    assert!(resolver(&m).is_none());
}

#[test]
fn origen_igual_destino_tiene_costo_cero() {
    let ruta = PlanificadorBomberos.ruta(&mapa_cuatro_nodos(), NodoId(2), NodoId(2)).unwrap();
    assert_eq!(ruta.nodos, vec![NodoId(2)]);
    assert_eq!(ruta.costo_s, 0.0);
}

#[test]
fn cien_pares_contra_petgraph_en_mapa_real() {
    let mut m = MapaDeLima::desde_json(include_str!("../../../datos/mapa_surco.json")).unwrap();
    for (i, arista) in m.aristas.iter_mut().enumerate() {
        arista.abierta = i % 3 != 0;
    }
    // El adaptador genérico sólo incluye abiertas: se aplica la excepción del vehículo a su copia.
    let mut utilizable = m.clone();
    utilizable.aristas.iter_mut().for_each(|a| a.abierta = true);
    let referencia = GrafoDeLima::desde_mapa(&utilizable);
    let propio = PlanificadorBomberos;
    let mut semilla: u64 = 20261118;
    for prueba in 0..100 {
        semilla = semilla.wrapping_mul(6364136223846793005).wrapping_add(1);
        let de = m.nodos[(semilla as usize) % m.nodos.len()].id;
        semilla = semilla.wrapping_mul(6364136223846793005).wrapping_add(1);
        let a = m.nodos[(semilla as usize) % m.nodos.len()].id;
        let (nuestro, esperado) = (propio.ruta(&m, de, a), referencia.ruta(de, a));
        match (nuestro, esperado) {
            (Some(ruta), Ok(refe)) => {
                assert_eq!(ruta.nodos.first(), Some(&de), "par {prueba}");
                assert_eq!(ruta.nodos.last(), Some(&a), "par {prueba}");
                let tolerancia = 1e-7 * refe.costo_s.abs().max(1.0);
                assert!(
                    (ruta.costo_s - refe.costo_s).abs() < tolerancia,
                    "par {prueba}: nuestro {}, petgraph {}",
                    ruta.costo_s,
                    refe.costo_s
                );
                let suma = costo_recorrido(&m, &ruta);
                assert!((suma - ruta.costo_s).abs() < tolerancia, "costo de ruta inconsistente");
            }
            (None, Err(ErrorDeRuta::SinCamino(_, _))) => {}
            otro => panic!("discrepancia en el par {prueba}: {otro:?}"),
        }
    }
}

fn costo_recorrido(mapa: &MapaDeLima, ruta: &Ruta) -> f64 {
    ruta.nodos
        .windows(2)
        .map(|par| {
            mapa.aristas
                .iter()
                .filter(|e| (e.u == par[0] && e.v == par[1]) || (e.v == par[0] && e.u == par[1]))
                .map(|e| e.costo_s())
                .min_by(|a, b| a.total_cmp(b))
                .expect("la ruta no puede usar calles inexistentes")
        })
        .sum()
}
