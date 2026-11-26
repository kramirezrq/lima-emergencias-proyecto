use lima_aguila_nucleo::{buscar_vivo, fichas_vivas, Catalogo, Datos, Decision, SesionViva};
use lima_contratos::{Evento, PlanId};
use std::sync::Arc;

fn plan(s: &SesionViva) -> PlanId {
    s.registro()
        .iter()
        .rev()
        .find_map(|m| match &m.evento {
            Evento::PlanPropuesto { plan } => Some(plan.plan_id),
            _ => None,
        })
        .expect("propuesta de E5 real")
}
fn movimiento(mensajes: &[lima_contratos::Mensaje]) -> bool {
    mensajes.iter().any(|m| {
        matches!(m.evento,
        Evento::UnidadEn { restante_m, .. } if restante_m > 0.0)
    })
}
async fn nueva(cap: usize, invalidar: bool) -> SesionViva {
    let mut d = Datos::incluidos().unwrap();
    d.doctrina.reglas.permitir_invalidar_plan_aprobado = invalidar;
    let e = buscar_vivo(&Catalogo::incluido().unwrap(), "aguila_bomberos_supervisado").unwrap();
    SesionViva::con_datos(e, Arc::new(d.mapa_escenarios), Arc::new(d.doctrina), cap).await.unwrap()
}
#[test]
fn caso_bomberos_catalogado_solo_con_entrada_real() {
    let c = Catalogo::incluido().unwrap();
    assert!(fichas_vivas(&c).iter().any(|f| f.nombre == "aguila_bomberos_supervisado" && f.ejecutable));
    let e = buscar_vivo(&c, "aguila_bomberos_supervisado").unwrap();
    assert_eq!(e.entradas.len(), 1);
    assert!(matches!(e.entradas[0].evento, Evento::IncidenteReportado { .. }));
}
#[tokio::test]
async fn si_y_cancelacion_detienen_bomberos_reales_en_bandejas_uno_y_64() {
    for cap in [1, 64] {
        let mut s = nueva(cap, true).await;
        let id = s.id().to_string();
        s.avanzar(&id, 10.0).await.unwrap();
        assert!(!movimiento(s.registro()));
        let p = plan(&s);
        let r = s.decidir(&id, Decision::Aprobar(p)).await.unwrap();
        assert!(r
            .mensajes
            .iter()
            .any(|m| m.origen == "despachador" && matches!(m.evento, Evento::UnidadAsignada { .. })));
        let r = s.avanzar(&id, 15.0).await.unwrap();
        assert!(movimiento(&r.mensajes));
        s.decidir(&id, Decision::Invalidar(p, "detener viaje".into())).await.unwrap();
        let r = s.avanzar(&id, 15.0).await.unwrap();
        assert!(!movimiento(&r.mensajes));
        assert!(!r.mensajes.iter().any(|m| matches!(m.evento, Evento::UnidadAsignada { .. })));
        s.cerrar().await.unwrap();
    }
}
#[tokio::test]
async fn no_y_epoca_antigua_no_despachan_bomberos() {
    let mut s = nueva(1, true).await;
    let id = s.id().to_string();
    s.avanzar(&id, 10.0).await.unwrap();
    let p = plan(&s);
    s.decidir(&id, Decision::Rechazar(p, "otra cartera".into())).await.unwrap();
    assert_ne!(plan(&s), p);
    s.avanzar(&id, 15.0).await.unwrap();
    assert!(!movimiento(s.registro()));
    assert!(!s.registro().iter().any(|m| matches!(m.evento, Evento::UnidadAsignada { .. })));
    s.reiniciar(&id).await.unwrap();
    let nuevo = s.id().to_string();
    s.avanzar(&nuevo, 10.0).await.unwrap();
    let p = plan(&s);
    let n = s.registro().len();
    assert!(s.decidir(&id, Decision::Aprobar(p)).await.is_err());
    assert_eq!(s.registro().len(), n);
    s.cerrar().await.unwrap();
}
#[tokio::test]
async fn doctrina_sigue_prohibiendo_cancelar_sin_evento_falso() {
    let mut s = nueva(64, false).await;
    let id = s.id().to_string();
    s.avanzar(&id, 10.0).await.unwrap();
    let p = plan(&s);
    s.decidir(&id, Decision::Aprobar(p)).await.unwrap();
    assert!(movimiento(&s.avanzar(&id, 15.0).await.unwrap().mensajes));
    let n = s.registro().len();
    assert!(s.decidir(&id, Decision::Invalidar(p, "no permitido".into())).await.is_err());
    assert_eq!(s.registro().len(), n);
    assert!(movimiento(&s.avanzar(&id, 5.0).await.unwrap().mensajes));
    s.cerrar().await.unwrap();
}
