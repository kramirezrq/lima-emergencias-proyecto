use agente_ambulancia::Ambulancia;
use agente_clinicas::{Clinicas, Politica};
use agente_despachador::Despachador;
use lima_adaptadores_canales_tokio::ordenar_canonico;
use lima_contratos::*;
use lima_simulador::{ComandanteSimulado, Escenario};
use pruebas_celdas_concurrentes::{actores::Sonda, mundo::ejecutor};
use std::sync::{Arc, Mutex};
fn escenario() -> Escenario {
    serde_json::from_str(include_str!(
        "../../../pruebas/ambulancia_clinicas_reales/escenarios/ambulancia_clinicas_reales.json"
    ))
    .unwrap()
}
fn efecto(log: Vec<Mensaje>) -> Vec<Mensaje> {
    ordenar_canonico(log.into_iter().filter(|m|matches!(m.evento,Evento::CamaReservada{..}|Evento::CamasDisponibles{..}|Evento::Derivacion{..}|Evento::ReservaSolicitud{..})||matches!(&m.evento,Evento::UnidadEn{unidad,nodo:NodoId(11),restante_m:0.0}if unidad.0=="AMB-01")).collect()).unwrap()
}
async fn corrida(capacidad: usize, con_e9: bool) -> Vec<Mensaje> {
    let s = escenario();
    let a = Arc::new(Mutex::new(Ambulancia::desde_unidad(&s.unidades[0])));
    let mut ex = ejecutor(capacidad, s.duracion_s);
    ex.registrar(Box::new(Sonda { real: a.clone(), nombre: "AMB-01".into() }));
    ex.registrar(Box::new(Ambulancia::desde_unidad(&s.unidades[1])));
    ex.registrar(Box::new(Despachador::nuevo(s.unidades).unwrap()));
    ex.registrar(Box::new(ComandanteSimulado));
    if con_e9 {
        let config = s.clinicas.into_iter().map(|c| (ClinicaId::nuevo(&c.id), c.libres)).collect();
        ex.registrar(Box::new(Clinicas::con_camas(config).con_politica(Politica {
            estancia_uci_s: 30.0,
            estancia_emerg_s: 30.0,
            estancia_gen_s: 30.0,
            ..Politica::default()
        })));
    }
    for m in s.entradas {
        assert!(matches!(m.evento, Evento::IncidenteReportado { .. }));
        ex.inyectar(m);
    }
    let log = tokio::time::timeout(std::time::Duration::from_secs(20), ex.ejecutar()).await.unwrap().unwrap();
    assert_eq!(a.lock().unwrap().tipo_ambulancia(), Some(TipoAmbulancia::III));
    println!("E1_H4 cap={capacidad} conE9={con_e9} mensajes={} tareasRetiradasPorEjecutor=true", log.len());
    log
}
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn ambulancia_y_clinicas_reales_tokio_mismo_efecto_clinico_que_sim() {
    let esperado = efecto(prueba_ambulancia_clinicas_reales::ejecutar(true, true, false, true).registro);
    for cap in [1, 64] {
        for _ in 0..3 {
            assert_eq!(efecto(corrida(cap, true).await), esperado);
        }
    }
}
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn sin_e9_tokio_no_inventa_reserva_ni_llegada_derivada() {
    let log = corrida(1, false).await;
    assert!(!log.iter().any(|m| matches!(m.evento, Evento::CamaReservada { .. })));
    assert!(!log
        .iter()
        .any(|m| matches!(m.evento, Evento::UnidadEn { nodo: NodoId(11), restante_m: 0.0, .. })));
}
