mod comun;
use agente_cobertura::{PlanificadorCobertura, Sector};
use comun::*;
use lima_contratos::*;
use std::collections::BTreeSet;

#[test]
fn flota_insuficiente_y_sin_flota_dejan_zonas_pendientes() {
    let mapa = mapa(4);
    let p = planificador(&mapa);
    let plan = p.planificar(&mapa.zonas, &flota(1), 0.0).unwrap();
    assert_eq!((plan.cubiertas.len(), plan.sin_cubrir.len(), plan.patrullas.len()), (1, 3, 1));
    assert_eq!(p.planificar(&mapa.zonas, &[], 100.0).unwrap().sin_cubrir.len(), 4);
}

#[test]
fn cierre_particiona_y_reabrir_recupera_sin_mutar_el_mapa() {
    let mapa = mapa(4);
    let original = mapa.clone();
    let mut p = planificador(&mapa);
    assert!(p.planificar(&mapa.zonas, &flota(2), 10.0).unwrap().sin_cubrir.is_empty());
    p.cambiar_calle(AristaId(2), false);
    let parcial = p.planificar(&mapa.zonas, &flota(2), 100.0).unwrap();
    assert_eq!(parcial.sin_cubrir, vec![ZonaId(2), ZonaId(3)]);
    p.cambiar_calle(AristaId(2), true);
    assert!(p.planificar(&mapa.zonas, &flota(2), 10.0).unwrap().sin_cubrir.is_empty());
    assert_eq!(mapa, original);
}

#[test]
fn cambia_el_orden_pero_no_el_plan_ni_la_unidad_usada_dos_veces() {
    let mut mapa = mapa(7);
    let mut unidades = flota(7);
    let antes = planificador(&mapa).planificar(&mapa.zonas, &unidades, 15.0).unwrap();
    mapa.nodos.reverse();
    mapa.aristas.reverse();
    mapa.zonas.reverse();
    unidades.reverse();
    let despues = planificador(&mapa).planificar(&mapa.zonas, &unidades, 15.0).unwrap();
    assert_eq!(antes, despues);
    assert_eq!(
        antes.patrullas.len(),
        antes.patrullas.iter().map(|p| &p.unidad).collect::<BTreeSet<_>>().len()
    );
}

#[test]
fn el_punto_intermedio_puede_cubrir_dos_zonas_aunque_no_sea_una_zona() {
    let mut mapa = mapa(3);
    mapa.zonas.retain(|z| z.nodo != NodoId(1));
    let p = planificador(&mapa);
    let plan = p.planificar(&mapa.zonas, &flota(1), 10.0).unwrap();
    assert!(plan.sin_cubrir.is_empty());
    assert_eq!(plan.patrullas[0].nodo, NodoId(1));
}

#[test]
fn jurisdicciones_y_componentes_no_se_confunden_con_cercania() {
    let mut mapa = mapa(4);
    for zona in &mut mapa.zonas[2..] {
        zona.distrito = "Otro distrito".into();
    }
    let sectores = vec![
        Sector::nuevo("Surco", [NodoId(0), NodoId(1)]).unwrap(),
        Sector::nuevo("Otro distrito", [NodoId(2), NodoId(3)]).unwrap(),
    ];
    let p = PlanificadorCobertura::nuevo(mapa.clone(), sectores).unwrap();
    let parcial = p.planificar(&mapa.zonas, &flota(2), 1000.0).unwrap();
    assert_eq!(parcial.sin_cubrir, vec![ZonaId(2), ZonaId(3)]);
    let mut unidades = flota(2);
    unidades[1].distrito = "Otro distrito".into();
    unidades[1].nodo = NodoId(2);
    let completo = p.planificar(&mapa.zonas, &unidades, 1000.0).unwrap();
    assert!(completo.sin_cubrir.is_empty());
    assert_eq!(completo.patrullas.len(), 2);
}

#[test]
fn rutas_rapidas_no_son_distancias_geometricas() {
    let mut mapa = mapa(3);
    mapa.aristas[0].largo_m = 10000.0;
    let p = planificador(&mapa);
    let plan = p.planificar(&mapa.zonas, &flota(3), 10.0).unwrap();
    assert_eq!(plan.patrullas.len(), 2);
    assert!(plan.sin_cubrir.is_empty());
}
