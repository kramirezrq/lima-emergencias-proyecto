mod comun;
use comun::*;
use lima_adaptadores_canales_tokio::{ordenar_canonico, Configuracion, Ejecutor};
use lima_contratos::*;
use lima_simulador::Simulador;
use std::{sync::Arc, time::Duration};
fn entrada(t: f64, evento: Evento) -> Mensaje {
    Mensaje { t, origen: "comandante".into(), evento }
}
fn entradas() -> Vec<Mensaje> {
    vec![
        entrada(2.0, Evento::PlanAprobado { plan_id: PlanId(1) }),
        entrada(20.0, Evento::PlanInvalidado { plan_id: PlanId(1), motivo: "detener".into() }),
    ]
}
fn actores() -> Instrumento {
    construir(&Caso { averia: false, e7: false, aprobar: false, ..Caso::default() })
}
fn simular_invalida() -> Vec<Mensaje> {
    let (m, d) = (mapa(), doctrina());
    let i = actores();
    let mut s = Simulador::nuevo(&m, &d, 1.0, 60.0);
    for a in i.actores {
        s.registrar(a);
    }
    for e in i.entradas.into_iter().chain(entradas()) {
        s.inyectar(e);
    }
    s.ejecutar().unwrap()
}
fn comprobar(log: &[Mensaje]) {
    assert!(
        log.iter().any(|m| m.t < 20.0
            && m.origen.starts_with("bomberos:")
            && matches!(m.evento,Evento::UnidadEn{restante_m,..}if restante_m>0.0)),
        "control de movimiento real"
    );
    assert!(
        log.iter().any(|m| matches!(m.evento,Evento::PlanPropuesto{ref plan}if plan.plan_id.0>1)),
        "E5 repropondrá sin autoaprobación"
    );
    assert!(
        !log.iter().any(|m| m.t >= 20.0
            && m.origen.starts_with("bomberos:")
            && matches!(m.evento,Evento::UnidadEn{restante_m,..}if restante_m>0.0)),
        "F03: sigue moviéndose tras invalidación"
    );
    assert!(
        !log.iter().any(|m| m.t >= 20.0 && matches!(m.evento, Evento::UnidadAveriada { .. })),
        "cancelar no es averiar"
    );
}
#[test]
fn control_sin_invalidacion_si_sigue_moviendo() {
    let (m, d) = (mapa(), doctrina());
    let i = actores();
    let mut s = Simulador::nuevo(&m, &d, 1.0, 30.0);
    for a in i.actores {
        s.registrar(a);
    }
    for e in i.entradas {
        s.inyectar(e);
    }
    s.inyectar(entradas()[0].clone());
    let log = s.ejecutar().unwrap();
    assert!(log
        .iter()
        .any(|m| m.t >= 20.0 && matches!(m.evento,Evento::UnidadEn{restante_m,..}if restante_m>0.0)));
}
#[test]
fn invalidar_plan_e5_detiene_bomberos_reales() {
    comprobar(&simular_invalida());
}
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn invalidacion_equivale_en_tokio_uno_y_sesenta_y_cuatro() {
    let esperado = simular_invalida();
    for capacidad in [1, 64] {
        let (m, d) = (mapa(), doctrina());
        let i = actores();
        let mut c = Configuracion::nueva(1.0, 60.0);
        c.capacidad_bandeja = capacidad;
        let mut e = Ejecutor::nuevo(Arc::new(m), Arc::new(d), c);
        for a in i.actores {
            e.registrar(a);
        }
        for m in i.entradas.into_iter().chain(entradas()) {
            e.inyectar(m);
        }
        let log = tokio::time::timeout(Duration::from_secs(20), e.ejecutar()).await.unwrap().unwrap();
        comprobar(&log);
        assert_eq!(ordenar_canonico(log).unwrap(), ordenar_canonico(esperado.clone()).unwrap());
    }
}
