mod comun;
use agente_policia::ReplicaPolicial;
use comun::replicacion::{ejecutar, Receptor};
use lima_contratos::*;

fn comprobar_productor(c: &comun::replicacion::Corrida) -> (Vec<&Mensaje>, usize) {
    let propias: Vec<_> = c
        .log
        .iter()
        .filter(|m| {
            m.origen == "policia"
                && matches!(m.evento, Evento::UnidadEn { .. } | Evento::UnidadAveriada { .. })
        })
        .collect();
    let gps = propias.iter().filter(|m| matches!(m.evento, Evento::UnidadEn { .. })).count();
    assert!(gps >= 5000);
    assert_eq!(c.retirados, 5);
    assert!(propias
        .iter()
        .any(|m| matches!(m.evento, Evento::UnidadEn { restante_m, .. } if restante_m > 0.0)));
    assert_eq!(propias.iter().filter(|m| matches!(m.evento, Evento::UnidadAveriada { .. })).count(), 1);
    assert!(c
        .log
        .iter()
        .any(|m| m.origen == "despachador" && matches!(m.evento, Evento::UnidadAsignada { .. })));
    (propias, gps)
}

#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn publicaciones_propias_alcanzan_cinco_replicas_de_producto() {
    let anterior = std::env::var_os("PRUEBA_RECEPTOR_ANTERIOR").is_some();
    for cap in [1, 64] {
        for invertido in [false, true] {
            let c = ejecutar(cap, invertido, true, anterior, 2500.0).await;
            let (propias, gps) = comprobar_productor(&c);
            let mapa = comun::mapa();
            let mut esperado = ReplicaPolicial::nueva("replay").unwrap();
            for m in &propias {
                esperado.aplicar(m, &mapa).unwrap();
            }
            for n in &c.recibidas {
                assert_eq!(
                    n.load(std::sync::atomic::Ordering::SeqCst),
                    propias.len(),
                    "REPLICAS_DEBEN_APLICAR_PUBLICACION_PROPIA"
                );
            }
            for r in &c.replicas {
                let r = r.lock().unwrap();
                match &*r {
                    Receptor::Nuevo(r) => {
                        assert_eq!(r.aplicadas(), propias.len());
                        assert_eq!(r.estado(), esperado.estado());
                    }
                    Receptor::Anterior(_) => {}
                }
            }
            // Replay de una réplica tardía y retransmisión de todo el registro no duplican estados.
            let n = esperado.aplicadas();
            for m in propias.iter().rev() {
                esperado.aplicar(m, &mapa).unwrap();
            }
            assert_eq!(esperado.aplicadas(), n);
            if let Some(dir) = std::env::var_os("POLICIA_PROOF_DIR") {
                let path = std::path::PathBuf::from(dir).join(format!("PUBLICACION_{cap}_{invertido}.json"));
                std::fs::write(path, serde_json::to_vec_pretty(&c.log).unwrap()).unwrap();
            }
            println!("POLICIA_PUBLICA cap={cap} invertido={invertido} GPS={gps} replicas=5 aplicadas={} retiradas=5", propias.len());
        }
    }
}
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn sin_productor_no_hay_cambios_inventados_en_replicas() {
    for cap in [1, 64] {
        let c = ejecutar(cap, true, false, false, 40.0).await;
        assert_eq!(c.retirados, 5);
        assert!(!c.log.iter().any(|m| m.origen == "policia"));
        for r in c.replicas {
            let r = r.lock().unwrap();
            let Receptor::Nuevo(r) = &*r else { unreachable!() };
            assert!(r.estado().is_empty());
            assert_eq!(r.aplicadas(), 0);
        }
    }
}
