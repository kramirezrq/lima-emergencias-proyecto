use lima_aguila_nucleo::{buscar_vivo, Catalogo, Datos, Decision, ErrorDeAguila, SesionViva};
use lima_contratos::{Evento, PlanId};
use std::sync::Arc;

async fn sesion(capacidad: usize) -> SesionViva {
    let d = Datos::incluidos().unwrap();
    let e = buscar_vivo(&Catalogo::incluido().unwrap(), "aguila_aprobacion_humana").unwrap();
    SesionViva::con_datos(e, Arc::new(d.mapa_escenarios), Arc::new(d.doctrina), capacidad).await.unwrap()
}
fn plan(s: &SesionViva) -> PlanId {
    s.registro()
        .iter()
        .rev()
        .find_map(|m| match &m.evento {
            Evento::PlanPropuesto { plan } => Some(plan.plan_id),
            _ => None,
        })
        .expect("E5 real propuso")
}
fn ordenes(s: &SesionViva) -> usize {
    s.registro().iter().filter(|m| matches!(m.evento, Evento::UnidadAsignada { .. })).count()
}
#[tokio::test]
async fn mismo_puerto_del_shell_no_mueve_sin_si_y_ordena_unica_vez() {
    let mut s = sesion(1).await;
    let id = s.id().to_string();
    s.avanzar(&id, 10.0).await.unwrap();
    assert_eq!(ordenes(&s), 0);
    assert!(!s
        .registro()
        .iter()
        .any(|m| matches!(m.evento, Evento::UnidadEn { restante_m, .. } if restante_m > 0.0)));
    let p = plan(&s);
    let r = s.decidir(&id, Decision::Aprobar(p)).await.unwrap();
    assert!(r
        .mensajes
        .iter()
        .any(|m| m.origen == "despachador" && matches!(m.evento, Evento::UnidadAsignada { .. })));
    assert_eq!(ordenes(&s), 1);
    assert!(r.reloj.corriendo, "el Sí reanuda el reloj del shell");
    assert!(s.decidir(&id, Decision::Aprobar(p)).await.is_err());
    assert_eq!(ordenes(&s), 1);
    s.tic(0.1).await.unwrap().expect("tick del shell tras el Sí");
    assert!(s.registro().iter().any(|m| m.origen == "AMB-01"
        && matches!(m.evento, Evento::UnidadEn { restante_m, .. } if restante_m > 0.0)));
    s.cerrar().await.unwrap();
}
#[tokio::test]
async fn rechazar_repropone_sin_orden_y_motivo_vacio_no_entra_al_bus() {
    let mut s = sesion(1).await;
    let id = s.id().to_string();
    s.avanzar(&id, 5.0).await.unwrap();
    let p = plan(&s);
    let n = s.registro().len();
    assert!(s.decidir(&id, Decision::Rechazar(p, " ".into())).await.is_err());
    assert_eq!(s.registro().len(), n);
    s.decidir(&id, Decision::Rechazar(p, "otra cartera".into())).await.unwrap();
    assert_ne!(plan(&s), p);
    assert_eq!(ordenes(&s), 0);
    assert!(s.decidir(&id, Decision::Aprobar(p)).await.is_err());
    let nuevo = plan(&s);
    s.decidir(&id, Decision::Aprobar(nuevo)).await.unwrap();
    assert_eq!(ordenes(&s), 1);
    s.cerrar().await.unwrap();
}
#[tokio::test]
async fn invalidar_detiene_ambulancia_real_sin_reaprobar_sucesor() {
    let mut s = sesion(1).await;
    let id = s.id().to_string();
    s.avanzar(&id, 5.0).await.unwrap();
    let p = plan(&s);
    s.decidir(&id, Decision::Aprobar(p)).await.unwrap();
    s.avanzar(&id, 2.0).await.unwrap();
    let r = s.decidir(&id, Decision::Invalidar(p, "detener".into())).await.unwrap();
    assert!(r.mensajes.iter().any(|m| matches!(m.evento, Evento::PlanInvalidado { .. })));
    let n = s.registro().len();
    s.avanzar(&id, 20.0).await.unwrap();
    assert!(!s.registro()[n..]
        .iter()
        .any(|m| matches!(m.evento,Evento::UnidadEn { restante_m, .. } if restante_m>0.0)));
    assert_eq!(ordenes(&s), 1);
    s.cerrar().await.unwrap();
}
#[tokio::test]
async fn reinicio_cambia_epoca_y_rechaza_clic_atrasado_aunque_repite_planid() {
    let mut s = sesion(1).await;
    let viejo = s.id().to_string();
    s.avanzar(&viejo, 5.0).await.unwrap();
    let p = plan(&s);
    s.reiniciar(&viejo).await.unwrap();
    let nuevo = s.id().to_string();
    assert_ne!(viejo, nuevo);
    s.avanzar(&nuevo, 5.0).await.unwrap();
    assert_eq!(plan(&s), p);
    assert!(matches!(s.decidir(&viejo, Decision::Aprobar(p)).await, Err(ErrorDeAguila::SesionAntigua)));
    assert_eq!(ordenes(&s), 0);
    s.cerrar().await.unwrap();
}
#[tokio::test]
async fn pausa_revision_y_limites_sin_reproducir_historial() {
    let mut s = sesion(64).await;
    let id = s.id().to_string();
    let r = s.iniciar(&id).unwrap();
    let p = s.pausar(&id).unwrap();
    assert!(p.revision > r.revision);
    assert!(s.tic(10.0).await.unwrap().is_none());
    assert_eq!(s.reloj().t, 0.0);
    assert!(s.avanzar(&id, f64::NAN).await.is_err());
    assert!(s.fijar_velocidad(&id, f64::INFINITY).is_err());
    assert!(s.avanzar(&id, -1.0).await.is_err());
    s.avanzar(&id, 5.0).await.unwrap();
    let n = s.registro().len();
    s.avanzar(&id, 0.0).await.unwrap();
    assert_eq!(n, s.registro().len());
    s.cerrar().await.unwrap();
}
#[tokio::test]
async fn decisiones_guionadas_se_omiten_no_son_aprobacion_humana() {
    let d = Datos::incluidos().unwrap();
    let c = Catalogo::incluido().unwrap();
    let e = buscar_vivo(&c, "plan_rechazado_repropone").unwrap();
    let mut s = SesionViva::nueva(e, &d).await.unwrap();
    assert_eq!(s.estado().resumen.decisiones_omitidas, 2);
    let id = s.id().to_string();
    s.avanzar(&id, 60.0).await.unwrap();
    assert_eq!(ordenes(&s), 0);
    assert!(!s.registro().iter().any(|m| matches!(m.evento, Evento::PlanAprobado { .. })));
    s.cerrar().await.unwrap();
}
