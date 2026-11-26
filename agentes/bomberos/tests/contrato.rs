mod comun;
use agente_bomberos::Bomberos;
use lima_contratos::{Agente, Evento};

#[test]
fn conserva_exactamente_las_tres_suscripciones_del_profesor() {
    let agente = Bomberos::default();
    for json in [
        r#"{"ev":"UnidadAsignada","unidad":"U-1","incidente":"INC-1"}"#,
        r#"{"ev":"CalleCerrada","arista":1,"motivo":"x","emisor":"MML","latencia_s":1.0,"confiabilidad":0.9}"#,
        r#"{"ev":"CalleReabierta","arista":1}"#,
    ] {
        let evento: Evento = serde_json::from_str(json).unwrap();
        assert!(agente.escucha(&evento));
    }
    assert!(!agente.escucha(&Evento::IncidenteReportado { incidente: comun::incendio("INC-1", 2) }));
}

#[test]
fn hay_una_instancia_por_unidad_y_un_solo_observador_incluso_sin_flota() {
    let miembros = comun::agentes(3);
    assert_eq!(miembros.iter().filter(|a| a.unidad_id().is_some()).count(), 3);
    assert_eq!(miembros.iter().filter(|a| a.unidad_id().is_none()).count(), 1);
    assert_eq!(comun::agentes(0).len(), 1);
    let ids: std::collections::BTreeSet<_> = miembros.iter().map(|a| a.id().0).collect();
    assert_eq!(ids.len(), 4);
}

#[test]
fn ids_duplicados_no_generan_dos_agentes_que_compartan_una_unidad() {
    let mut us = comun::unidades(1);
    us.push(us[0].clone());
    assert!(Bomberos::flota_disponible(us, vec![]).is_err());
    assert!(
        Bomberos::flota_disponible(vec![], vec![comun::incendio("X", 1), comun::incendio("X", 1)]).is_err()
    );
}
