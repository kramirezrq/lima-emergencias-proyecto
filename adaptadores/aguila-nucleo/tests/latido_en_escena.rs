use lima_aguila_nucleo::{buscar_vivo, Catalogo, Datos, Decision, SesionViva};
use lima_contratos::Evento;
#[tokio::test]
async fn llegada_y_espera_no_pierden_senal_ni_invalidan_el_plan() {
    let d = Datos::incluidos().unwrap();
    let e = buscar_vivo(&Catalogo::incluido().unwrap(), "aguila_aprobacion_humana").unwrap();
    assert!(e.fallas.is_empty());
    let mut s = SesionViva::nueva(e, &d).await.unwrap();
    let id = s.id().to_string();
    s.avanzar(&id, 5.0).await.unwrap();
    let p = s
        .registro()
        .iter()
        .find_map(|m| match &m.evento {
            Evento::PlanPropuesto { plan } => Some(plan.plan_id),
            _ => None,
        })
        .unwrap();
    s.decidir(&id, Decision::Aprobar(p)).await.unwrap();
    s.avanzar(&id, 220.0).await.unwrap();
    let llegada = s.registro().iter().find(|m| matches!(&m.evento, Evento::UnidadEn { unidad, nodo, restante_m } if unidad.0 == "AMB-01" && nodo.0 == 6 && *restante_m == 0.0)).expect("llegada real");
    assert!(s.reloj().t - llegada.t > d.doctrina.enlace.silencio_max_s);
    assert!(
        !s.registro().iter().any(|m| matches!(
            m.evento,
            Evento::UnidadSinSenal { .. } | Evento::PlanInvalidado { .. }
        )),
        "falsa pérdida o invalidación"
    );
    assert!(s.registro().iter().any(|m| m.t > llegada.t + d.doctrina.enlace.silencio_max_s && matches!(&m.evento, Evento::UnidadEn { unidad, nodo, restante_m } if unidad.0 == "AMB-01" && nodo.0 == 6 && *restante_m == 0.0)));
    s.cerrar().await.unwrap();
}
