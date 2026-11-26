use lima_aguila_nucleo::{buscar_vivo, Catalogo, Datos, Decision, SesionViva};
use lima_contratos::Evento;
#[tokio::test]
async fn cierre_y_sin_senal_vienen_de_agentes_reales_no_de_salida_prefabricada() {
    let d = Datos::incluidos().unwrap();
    let e = buscar_vivo(&Catalogo::incluido().unwrap(), "aguila_alertas_en_vivo").unwrap();
    assert!(!e.entradas.iter().any(|m| matches!(
        m.evento,
        Evento::UnidadSinSenal { .. } | Evento::ReporteDeCampo { .. } | Evento::CalleCerrada { .. }
    )));
    let mut s = SesionViva::nueva(e, &d).await.unwrap();
    let id = s.id().to_string();
    s.avanzar(&id, 5.0).await.unwrap();
    let p = s
        .registro()
        .iter()
        .rev()
        .find_map(|m| if let Evento::PlanPropuesto { plan } = &m.evento { Some(plan.plan_id) } else { None })
        .unwrap();
    s.decidir(&id, Decision::Aprobar(p)).await.unwrap();
    s.avanzar(&id, 60.0).await.unwrap();
    assert!(s
        .registro()
        .iter()
        .any(|m| m.origen == "infraestructura" && matches!(m.evento, Evento::CalleCerrada { .. })));
    assert!(s
        .registro()
        .iter()
        .any(|m| m.origen == "infraestructura" && matches!(m.evento, Evento::CalleReabierta { .. })));
    assert!(s
        .registro()
        .iter()
        .any(|m| m.origen == "enlace-de-campo" && matches!(m.evento, Evento::UnidadSinSenal { .. })));
    assert!(s.registro().iter().any(|m| m.origen == "enlace-de-campo"
        && matches!(&m.evento,Evento::ReporteDeCampo{detalle,..}if detalle.starts_with("DUDOSO:"))));
    assert!(!s.registro().iter().any(|m| m.origen == "AMB-01"
        && m.t >= 8.0
        && m.t < 70.0
        && matches!(m.evento, Evento::UnidadEn { .. })));
    s.cerrar().await.unwrap();
}
