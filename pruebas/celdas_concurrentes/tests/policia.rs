use agente_infraestructura::Infraestructura;
use agente_policia::Policia;
use lima_contratos::*;
use pruebas_celdas_concurrentes::{mundo::ejecutor, replicas::Replica};
use std::sync::{Arc, Mutex};
async fn corrida(capacidad: usize, productor: bool) {
    let mut ex = ejecutor(capacidad, 12.0);
    let mut replicas = vec![];
    for i in 0..5 {
        let real = Arc::new(Mutex::new(Policia::default()));
        let recibos = Arc::new(Mutex::new(vec![]));
        ex.registrar(Box::new(Replica {
            nombre: format!("policia-replica-{i}"),
            real: real.clone(),
            recibos: recibos.clone(),
        }));
        replicas.push((real, recibos));
    }
    if productor {
        ex.registrar(Box::new(Infraestructura::default()));
    }
    for (t, d) in [(1.0, 3.0), (7.0, 2.0)] {
        ex.inyectar(Mensaje {
            t,
            origen: "operador-simulado".into(),
            evento: Evento::OrdenCierre {
                arista: AristaId(0),
                motivo: "prueba de difusión".into(),
                duracion_s: Some(d),
                emisor: Emisor::Mml,
            },
        });
    }
    let log = tokio::time::timeout(std::time::Duration::from_secs(20), ex.ejecutar()).await.unwrap().unwrap();
    let publicaciones = log
        .iter()
        .filter(|m| matches!(m.evento, Evento::CalleCerrada { .. } | Evento::CalleReabierta { .. }))
        .count();
    assert_eq!(publicaciones, if productor { 4 } else { 0 });
    for (real, recibos) in replicas {
        let r = recibos.lock().unwrap();
        assert_eq!(r.len(), if productor { 4 } else { 0 });
        assert!(r.iter().all(|r| r.origen == "infraestructura"));
        if productor {
            assert_eq!(r.iter().map(|r| r.cerrada).collect::<Vec<_>>(), [true, false, true, false]);
        }
        assert!(!real.lock().unwrap().transito().esta_cerrada(AristaId(0)));
    }
    println!("POLICIA_H5 cap={capacidad} productorInfra={productor} publicaciones={publicaciones} replicas5 estadoConvergente=true");
}
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn difusion_real_a_cinco_replicas_de_policia() {
    for cap in [1, 64] {
        for _ in 0..3 {
            corrida(cap, true).await;
        }
    }
}
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn sin_infraestructura_no_se_fabrican_cierres() {
    corrida(1, false).await;
}
