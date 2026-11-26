use lima_aguila_nucleo::{buscar_vivo, Catalogo, Datos, Decision, SesionViva};
use lima_contratos::{Evento, PlanId};

#[tokio::test]
async fn calle_cerrada_y_reapertura_cumple_el_original_con_si_explicito() {
    let d = Datos::incluidos().unwrap();
    let e = buscar_vivo(&Catalogo::incluido().unwrap(), "calle_cerrada_y_reapertura").unwrap();
    let mut s = SesionViva::nueva(e.clone(), &d).await.unwrap();
    let id = s.id().to_string();
    assert!(s.estado().resumen.agentes.iter().any(|a| a == "policia"));
    s.avanzar(&id, 10.0).await.unwrap();
    assert!(!s
        .registro()
        .iter()
        .any(|m| matches!(m.evento, Evento::UnidadAsignada { .. })));
    s.decidir(&id, Decision::Aprobar(PlanId(1))).await.unwrap();
    s.avanzar(&id, e.duracion_s - 10.0).await.unwrap();
    lima_simulador::verificar(s.registro(), &e.esperados).unwrap();
    assert!(s.registro().iter().any(|m| m.origen == "policia"
        && matches!(&m.evento, Evento::UnidadEn { unidad, .. } if unidad.0 == "PAT-01")));
    s.cerrar().await.unwrap();
}
#[tokio::test]
async fn patrulla_real_sin_si_no_recibe_asignacion_y_conserva_posicion() {
    let d = Datos::incluidos().unwrap();
    let e = buscar_vivo(&Catalogo::incluido().unwrap(), "calle_cerrada_y_reapertura").unwrap();
    let mut s = SesionViva::nueva(e, &d).await.unwrap();
    let id = s.id().to_string();
    s.avanzar(&id, 180.0).await.unwrap();
    assert!(!s
        .registro()
        .iter()
        .any(|m| matches!(m.evento, Evento::UnidadAsignada { .. })));
    assert!(s.registro().iter().filter(|m| m.origen == "policia").any(
        |m| matches!(&m.evento, Evento::UnidadEn{unidad,nodo,..} if unidad.0=="PAT-01" && nodo.0==9)
    ));
    assert!(!s.registro().iter().any(
        |m| matches!(&m.evento, Evento::UnidadEn{unidad,nodo,..} if unidad.0=="PAT-01" && nodo.0!=9)
    ));
    s.cerrar().await.unwrap();
}
#[test]
fn ampliar_policia_no_habilita_actores_ni_salidas_no_compuestas() {
    let c = Catalogo::incluido().unwrap();
    for name in ["rina_notifica_pnp", "particion_3_2"] {
        assert!(buscar_vivo(&c, name).is_err(), "{name}");
    }
}
