use agente_cobertura::{PlanificadorCobertura, Sector};
use lima_contratos::{
    mapa::{Arista, Nodo, Zona},
    *,
};
const EDGES: [(usize, usize); 6] = [(0, 1), (0, 2), (0, 3), (1, 3), (1, 4), (2, 5)];
fn mapa() -> MapaDeLima {
    MapaDeLima {
        nodos: (0..6).map(|i| Nodo { id: NodoId(i), lat: 0.0, lon: 0.0, nombre: format!("N{i}") }).collect(),
        aristas: EDGES
            .iter()
            .enumerate()
            .map(|(i, &(a, b))| Arista {
                id: AristaId(i as u32),
                u: NodoId(a as u32),
                v: NodoId(b as u32),
                largo_m: 10.0,
                vel_kmh: 36.0,
                abierta: true,
            })
            .collect(),
        zonas: (0..6).map(|i| Zona { id: ZonaId(i), nodo: NodoId(i), distrito: "Surco".into() }).collect(),
        clinicas: vec![],
    }
}
fn optimo_exhaustivo() -> u32 {
    let mut dist = [[99u32; 6]; 6];
    for (i, fila) in dist.iter_mut().enumerate() {
        fila[i] = 0;
    }
    for (a, b) in EDGES {
        dist[a][b] = 1;
        dist[b][a] = 1;
    }
    for k in 0..6 {
        for i in 0..6 {
            for j in 0..6 {
                dist[i][j] = dist[i][j].min(dist[i][k] + dist[k][j]);
            }
        }
    }
    (1u32..64)
        .filter(|m| (0..6).all(|z| (0..6).any(|n| m & (1 << n) != 0 && dist[n][z] <= 1)))
        .map(u32::count_ones)
        .min()
        .unwrap()
}
fn flota(n: u32) -> Vec<Unidad> {
    (0..n)
        .map(|i| Unidad {
            id: UnidadId::nuevo(&format!("SER-{i}")),
            tipo: TipoUnidad::Serenazgo,
            nodo: NodoId(0),
            distrito: "Surco".into(),
            tipo_ambulancia: None,
        })
        .collect()
}
#[test]
fn dos_patrullas_cubren_seis_zonas_cuando_existe_plan_de_dos() {
    let mapa = mapa();
    let opt = optimo_exhaustivo();
    assert_eq!(opt, 2);
    let p =
        PlanificadorCobertura::nuevo(mapa.clone(), vec![Sector::nuevo("Surco", (0..6).map(NodoId)).unwrap()])
            .unwrap();
    let dos = p.planificar(&mapa.zonas, &flota(2), 1.0).unwrap();
    let tres = p.planificar(&mapa.zonas, &flota(3), 1.0).unwrap();
    println!("ORACULO_OPTIMO={opt}; DOS={dos:?}; TRES={tres:?}");
    assert_eq!(dos.patrullas.len(), 2);
    assert!(dos.sin_cubrir.is_empty());
    assert_eq!(dos.cubiertas.len(), 6);
    assert_eq!(tres.patrullas.len(), 3);
    assert!(tres.sin_cubrir.is_empty());
    assert!(3.0 / 2.0 <= 1.0 + 6f64.ln());
    let una = p.planificar(&mapa.zonas, &flota(1), 1.0).unwrap();
    assert!(!una.sin_cubrir.is_empty());
}
