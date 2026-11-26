use lima_adaptadores_canales_tokio::{ordenar_canonico, Configuracion, Ejecutor};
use lima_aguila_nucleo::{buscar_vivo, Catalogo, Datos, Decision, SesionViva};
use lima_contratos::{Evento, PlanId};
use std::sync::Arc;

#[tokio::test]
async fn doctrina_prohibe_invalidar_sin_publicar_error_en_bus() {
    let mut d = Datos::incluidos().unwrap();
    d.doctrina.reglas.permitir_invalidar_plan_aprobado = false;
    let e = buscar_vivo(&Catalogo::incluido().unwrap(), "aguila_aprobacion_humana").unwrap();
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
    let n = s.registro().len();
    assert!(s.decidir(&id, Decision::Invalidar(p, "no".into())).await.is_err());
    assert_eq!(n, s.registro().len());
    s.cerrar().await.unwrap();
}
#[tokio::test]
async fn actor_no_compuesto_falla_en_vez_de_usar_falso() {
    let c = Catalogo::incluido().unwrap();
    assert!(buscar_vivo(&c, "rina_notifica_pnp").is_err());
    let d = Datos::incluidos().unwrap();
    let mut e = buscar_vivo(&c, "aguila_aprobacion_humana").unwrap();
    e.unidades[0].id.0 = "comandante".into();
    assert!(SesionViva::nueva(e, &d).await.is_err());
}
#[tokio::test]
async fn configuraciones_temporales_invalidas_se_rechazan_antes_de_lanzar_tareas() {
    let d = Datos::incluidos().unwrap();
    for tick in [0.0, -1.0, f64::NAN, f64::INFINITY, 0.000001] {
        let e = Ejecutor::nuevo(
            Arc::new(d.mapa_escenarios.clone()),
            Arc::new(d.doctrina.clone()),
            Configuracion::nueva(tick, 1000.0),
        );
        assert!(e.iniciar().is_err());
    }
}
#[tokio::test]
async fn canales_acotados_son_repetibles_sin_decisiones_fabricadas() {
    let d = Datos::incluidos().unwrap();
    let e = buscar_vivo(&Catalogo::incluido().unwrap(), "aguila_aprobacion_humana").unwrap();
    let mut referencia = None;
    for cap in [1, 64] {
        for _ in 0..12 {
            let mut s = SesionViva::con_datos(
                e.clone(),
                Arc::new(d.mapa_escenarios.clone()),
                Arc::new(d.doctrina.clone()),
                cap,
            )
            .await
            .unwrap();
            let id = s.id().to_string();
            s.avanzar(&id, 5.0).await.unwrap();
            s.decidir(&id, Decision::Aprobar(PlanId(1))).await.unwrap();
            s.avanzar(&id, 170.0).await.unwrap();
            let registro = ordenar_canonico(s.registro().to_vec()).unwrap();
            if let Some(r) = &referencia {
                assert_eq!(&registro, r);
            } else {
                referencia = Some(registro);
            }
            s.cerrar().await.unwrap();
        }
    }
}
