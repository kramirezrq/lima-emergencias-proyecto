mod comun;
use agente_cobertura::{Cobertura, Sector};
use agente_consenso::Consenso;
use agente_serenazgo::{Serenazgo, Territorio, Vecino};
use comun::*;
use lima_adaptadores_canales_tokio::{ordenar_canonico, Configuracion, Ejecutor};
use lima_contratos::*;
use lima_simulador::Simulador;
use std::{
    sync::{
        atomic::{AtomicUsize, Ordering},
        Arc,
    },
    time::Duration,
};
fn actores(m: &MapaDeLima) -> Vec<Box<dyn Agente + Send>> {
    let f = vec![unidad("SER-A", 0)];
    let t = Territorio::nuevo("Surco", [NodoId(0), NodoId(1)]).unwrap();
    let v = Vecino::nuevo("Lima", Territorio::nuevo("San Borja", [NodoId(2), NodoId(3), NodoId(4)]).unwrap())
        .unwrap();
    vec![
        Box::new(Serenazgo::con_flota(t, f.clone()).con_vecinos("Lima", vec![v]).unwrap()),
        Box::new(
            Cobertura::configurada(
                m.clone(),
                f.clone(),
                vec![Sector::nuevo("Surco", [NodoId(0), NodoId(1)]).unwrap()],
            )
            .unwrap(),
        ),
        Box::new(Consenso::nuevo(5, 42).con_flota(f)),
    ]
}
fn entradas() -> Vec<Mensaje> {
    vec![
        mensaje(1.0, Evento::IncidenteReportado { incidente: incidente("I-1", 4, "San Borja", 2) }),
        mensaje(
            3.0,
            Evento::UnidadAsignada {
                unidad: UnidadId::nuevo("SER-A"),
                incidente: IncidenteId::nuevo("I-1"),
                plan_id: Some(PlanId(1)),
                destino: None,
                tipo_ambulancia: None,
            },
        ),
    ]
}
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn e4_con_e7_real_cruza_igual_en_tokio_y_simulador_sin_perder_el_hueco() {
    let (mut mapa, doctrina) = (mapa(), doctrina());
    mapa.zonas[0].nodo = NodoId(0);
    let mut sim = Simulador::nuevo(&mapa, &doctrina, 1.0, 30.0);
    for a in actores(&mapa) {
        sim.registrar(a);
    }
    for m in entradas() {
        sim.inyectar(m);
    }
    let esperado = ordenar_canonico(sim.ejecutar().unwrap()).unwrap();
    let mut cfg = Configuracion::nueva(1.0, 30.0);
    cfg.capacidad_bandeja = 1;
    let mut e = Ejecutor::nuevo(Arc::new(mapa.clone()), Arc::new(doctrina), cfg);
    let retirados = Arc::new(AtomicUsize::new(0));
    for a in actores(&mapa) {
        e.registrar(Box::new(Vigilar(a, retirados.clone())));
    }
    for m in entradas() {
        e.inyectar(m);
    }
    let log = tokio::time::timeout(Duration::from_secs(10), e.ejecutar()).await.unwrap().unwrap();
    assert_eq!(ordenar_canonico(log.clone()).unwrap(), esperado);
    assert_eq!(retirados.load(Ordering::SeqCst), 3);
    assert!(log.iter().any(|m| m.origen == "consenso" && matches!(m.evento, Evento::CruceAcordado { .. })));
    assert!(log
        .iter()
        .any(|m| matches!(m.evento, Evento::UnidadEn { nodo: NodoId(4), restante_m: 0.0, .. })));
    assert_eq!(
        log.iter().rev().find_map(|m| if let Evento::Cobertura { zonas_cubiertas, .. } = m.evento {
            Some(zonas_cubiertas)
        } else {
            None
        }),
        Some(0)
    );
}
