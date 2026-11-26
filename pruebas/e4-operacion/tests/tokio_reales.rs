mod comun;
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

async fn comparar(cierre: bool) {
    let (mapa, doctrina) = (mapa(), doctrina());
    let mut sim = Simulador::nuevo(&mapa, &doctrina, 1.0, 30.0);
    for a in agentes(&mapa) {
        sim.registrar(a);
    }
    for m in entradas(cierre) {
        sim.inyectar(m);
    }
    let esperado = ordenar_canonico(sim.ejecutar().unwrap()).unwrap();
    let mut cfg = Configuracion::nueva(1.0, 30.0);
    cfg.capacidad_bandeja = 1;
    let mut ejec = Ejecutor::nuevo(Arc::new(mapa.clone()), Arc::new(doctrina), cfg);
    let retirados = Arc::new(AtomicUsize::new(0));
    for a in agentes(&mapa) {
        ejec.registrar(Box::new(Vigilar(a, retirados.clone())));
    }
    for m in entradas(cierre) {
        ejec.inyectar(m);
    }
    let log = tokio::time::timeout(Duration::from_secs(10), ejec.ejecutar()).await.unwrap().unwrap();
    assert_eq!(ordenar_canonico(log.clone()).unwrap(), esperado);
    assert_eq!(retirados.load(Ordering::SeqCst), 4, "todas las tareas liberaron sus agentes");
    let final_cobertura = log
        .iter()
        .rev()
        .find_map(|m| {
            if let Evento::Cobertura { zonas_cubiertas, .. } = m.evento {
                Some(zonas_cubiertas)
            } else {
                None
            }
        })
        .unwrap();
    assert_eq!(final_cobertura, if cierre { 0 } else { 1 });
    assert!(log.iter().any(|m| matches!(m.evento, Evento::PlanAprobado { .. })));
}
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn e4_reales_y_e5_aprobado_son_equivalentes_al_simulador() {
    comparar(false).await;
}
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cierre_inaccesible_conserva_reserva_y_no_inventa_cobertura_en_tokio() {
    comparar(true).await;
}
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn cinco_mil_posiciones_con_bandeja_uno_no_se_pierden_y_apagan() {
    let (mapa, doctrina) = (mapa(), doctrina());
    let mut cfg = Configuracion::nueva(1.0, 5000.0);
    cfg.capacidad_bandeja = 1;
    let mut ejec = Ejecutor::nuevo(Arc::new(mapa.clone()), Arc::new(doctrina), cfg);
    let retirados = Arc::new(AtomicUsize::new(0));
    for a in agentes(&mapa).into_iter().skip(1).take(2) {
        ejec.registrar(Box::new(Vigilar(a, retirados.clone())));
    }
    for i in 0..5000 {
        ejec.inyectar(mensaje(
            i as f64,
            Evento::UnidadEn { unidad: UnidadId::nuevo("SER-Z"), nodo: NodoId(i % 5), restante_m: 0.0 },
        ));
    }
    let log = tokio::time::timeout(Duration::from_secs(30), ejec.ejecutar()).await.unwrap().unwrap();
    assert_eq!(log.iter().filter(|m| matches!(m.evento, Evento::UnidadEn { .. })).count(), 5000);
    assert_eq!(retirados.load(Ordering::SeqCst), 2);
}
