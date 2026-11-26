mod comun;
use comun::*;
use lima_contratos::*;
#[test]
fn nominal_dos_maquinas_reales_llegan_sin_averia() {
    let r = simular(Caso { averia: false, ..Caso::default() });
    assert_eq!(
        r.log
            .iter()
            .filter(|m| m.origen == "despachador" && matches!(m.evento, Evento::UnidadAsignada { .. }))
            .count(),
        2
    );
    assert_eq!(r.estado.ocupadas.len(), 2);
    assert!(r.estado.indisponibles.is_empty());
    assert!(r.log.iter().any(
        |m| matches!(&m.evento,Evento::UnidadEn{unidad,nodo:NodoId(2),restante_m:0.0}if unidad.0=="BOM-000")
    ));
}
#[test]
fn averia_por_evento_detiene_y_el_reemplazo_decidido_por_e7_real_llega() {
    let r = simular(Caso::default());
    for m in &r.log {
        println!("{}", serde_json::to_string(m).unwrap());
    }
    validar_reemplazo(&r);
}
#[test]
fn averia_por_api_real_y_duplicado_no_reasignan_dos_veces() {
    for api in [true, false] {
        let r = simular(Caso { api, duplicar: true, ..Caso::default() });
        validar_reemplazo(&r);
    }
}
#[test]
fn sin_e7_se_detiene_y_no_inventa_orden_sustituta() {
    let r = simular(Caso { e7: false, ..Caso::default() });
    assert!(!r
        .log
        .iter()
        .any(|m| m.origen == "consenso" && matches!(m.evento, Evento::UnidadAsignada { .. })));
    assert!(!r
        .log
        .iter()
        .any(|m| m.t >= 20.0 && matches!(&m.evento,Evento::UnidadEn{unidad,..}if unidad.0=="BOM-000")));
    assert!(!r
        .log
        .iter()
        .any(|m| m.origen.starts_with("bomberos") && matches!(m.evento, Evento::UnidadAsignada { .. })));
    assert!(r.log.iter().any(|m| m.origen == "despachador"
        && matches!(&m.evento,Evento::UnidadAsignada{unidad,..}if unidad.0=="BOM-002")));
    assert_eq!(r.estado.indisponibles, vec![UnidadId::nuevo("BOM-000")]);
}
#[test]
fn sin_aprobacion_no_se_ejecuta_un_plan_por_el_hecho_de_haber_una_averia() {
    let r = simular(Caso { aprobar: false, ..Caso::default() });
    assert!(!r.log.iter().any(|m| matches!(m.evento, Evento::UnidadAsignada { .. })));
    assert!(!r.log.iter().any(|m| matches!(m.evento,Evento::UnidadEn{restante_m,..}if restante_m>0.0)));
}
#[test]
fn sin_repuesto_deficit_explicito_una_sola_vez_sin_resucitar_maquina() {
    for (api, e7) in [(false, true), (true, true), (false, false), (true, false)] {
        let r = simular(Caso { unidades: 2, api, e7, ..Caso::default() });
        let deficits: Vec<_> = r.log.iter().filter(|m| matches!(m.evento, Evento::Deficit { .. })).collect();
        assert_eq!(deficits.len(), 1, "el fallo no se cuenta dos veces entre E7 y el observador");
        assert!(matches!(deficits[0].evento, Evento::Deficit { faltan: 1, .. }));
        assert!(!r
            .log
            .iter()
            .any(|m| m.origen == "consenso" && matches!(m.evento, Evento::UnidadAsignada { .. })));
        assert_eq!(r.estado.indisponibles, vec![UnidadId::nuevo("BOM-000")]);
    }
}
