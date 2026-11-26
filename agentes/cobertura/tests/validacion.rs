mod comun;
use agente_cobertura::{Cobertura, ErrorDeCobertura, PlanificadorCobertura, Sector};
use comun::*;
use lima_contratos::*;

#[test]
fn tiempos_y_zonas_invalidas_no_se_confunden_con_cobertura_completa() {
    let mapa = mapa(3);
    let p = planificador(&mapa);
    for tiempo in [-1.0, f64::NAN, f64::INFINITY] {
        assert!(matches!(
            p.planificar(&mapa.zonas, &flota(3), tiempo),
            Err(ErrorDeCobertura::TiempoInvalido)
        ));
    }
    let mut duplicadas = mapa.zonas.clone();
    duplicadas.push(mapa.zonas[0].clone());
    assert!(matches!(p.planificar(&duplicadas, &flota(3), 10.0), Err(ErrorDeCobertura::ZonaInvalida(0))));
    let mut inventada = mapa.zonas[0].clone();
    inventada.nodo = NodoId(2);
    assert!(p.planificar(&[inventada], &flota(3), 10.0).is_err());
}

#[test]
fn no_acepta_dos_copias_de_la_misma_unidad() {
    let mapa = mapa(3);
    let mut unidades = flota(2);
    unidades.push(unidades[0].clone());
    assert!(matches!(
        planificador(&mapa).planificar(&mapa.zonas, &unidades, 10.0),
        Err(ErrorDeCobertura::UnidadRepetida(_))
    ));
    assert!(Cobertura::configurada(mapa, unidades, vec![sector(3)]).is_err());
}

#[test]
fn sector_faltante_repetido_o_con_nodos_ajenos_se_rechaza() {
    let mapa = mapa(3);
    assert!(PlanificadorCobertura::nuevo(mapa.clone(), vec![]).is_err());
    assert!(PlanificadorCobertura::nuevo(mapa.clone(), vec![sector(3), sector(3)]).is_err());
    assert!(PlanificadorCobertura::nuevo(mapa, vec![Sector::nuevo("Surco", [NodoId(99)]).unwrap()]).is_err());
}

#[test]
fn aristas_de_costo_invalido_y_sin_patruyas_alcanzables_no_fabrican_puntos() {
    let mut mapa = mapa(3);
    mapa.aristas[0].largo_m = -1.0;
    assert!(matches!(
        planificador(&mapa).planificar(&mapa.zonas, &flota(3), 10.0),
        Err(ErrorDeCobertura::CostoInvalido(1))
    ));
    let mut mapa = comun::mapa(3);
    mapa.aristas.iter_mut().for_each(|a| a.abierta = false);
    let plan = planificador(&mapa).planificar(&mapa.zonas, &flota(3), 1000.0).unwrap();
    assert_eq!(plan.cubiertas, vec![ZonaId(0)]);
    assert_eq!(plan.sin_cubrir.len(), 2);
}
