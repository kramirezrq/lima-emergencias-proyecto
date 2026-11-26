mod comun;
use comun::*;
use lima_adaptadores_canales_tokio::{ordenar_canonico, Configuracion, Ejecutor};
use lima_contratos::*;
use std::{
    sync::{
        atomic::{AtomicUsize, Ordering},
        Arc,
    },
    time::Duration,
};
async fn ejecutar(c: Caso, capacidad: usize, larga: bool) -> Resultado {
    let (m, d) = (mapa(), doctrina());
    let i = construir(&c);
    let n = i.actores.len();
    let mut cfg = Configuracion::nueva(1.0, if larga { 6000.0 } else { 180.0 });
    cfg.capacidad_bandeja = capacidad;
    let mut e = Ejecutor::nuevo(Arc::new(m), Arc::new(d), cfg);
    let retirados = Arc::new(AtomicUsize::new(0));
    for a in i.actores {
        e.registrar(Box::new(Vigilar(a, retirados.clone())));
    }
    for m in i.entradas {
        e.inyectar(m);
    }
    if larga {
        for t in 2..5002 {
            e.inyectar(Mensaje {
                t: t as f64,
                origen: "reentrega-de-control".into(),
                evento: Evento::UnidadAsignada {
                    unidad: UnidadId::nuevo("BOM-001"),
                    incidente: IncidenteId::nuevo("INC-1"),
                    plan_id: Some(PlanId(1)),
                    destino: None,
                    tipo_ambulancia: None,
                },
            });
        }
    }
    let log = tokio::time::timeout(Duration::from_secs(30), e.ejecutar()).await.unwrap().unwrap();
    assert_eq!(retirados.load(Ordering::SeqCst), n);
    let estado = i.unidad.lock().unwrap().estado_flota().unwrap();
    Resultado { log, estado, ordenes: i.ordenes.load(Ordering::SeqCst) }
}
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn e2_e5_e7_reales_equivalen_al_simulador_en_bandejas_uno_y_sesenta_y_cuatro() {
    for averia in [false, true] {
        for invertir in [false, true] {
            let c = Caso { averia, invertir, momento_averia: 20.5, ..Caso::default() };
            let esperado = simular(c.clone());
            for capacidad in [1, 64] {
                let r = ejecutar(c.clone(), capacidad, false).await;
                assert_eq!(
                    ordenar_canonico(r.log.clone()).unwrap(),
                    ordenar_canonico(esperado.log.clone()).unwrap()
                );
                assert_eq!(r.estado, esperado.estado);
                if averia {
                    validar_reemplazo_desde(&r, 20.5);
                }
            }
        }
    }
}
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn cinco_mil_reentregas_no_se_pierden_ni_reinician_el_viaje_y_cierran() {
    let r = ejecutar(Caso { averia: false, e7: false, ..Caso::default() }, 1, true).await;
    assert_eq!(r.log.iter().filter(|m| m.origen == "reentrega-de-control").count(), 5000);
    assert_eq!(r.ordenes, 5002); // 5000 reentregas + dos órdenes originales de E5.
    assert_eq!(r.estado.ocupadas.len(), 2);
    assert!(r.estado.indisponibles.is_empty());
    let primera=r.log.iter().find(|m|matches!(&m.evento,Evento::UnidadEn{unidad,nodo:NodoId(2),restante_m:0.0}if unidad.0=="BOM-001")).unwrap();
    assert!(primera.t < 100.0, "una reentrega no reinicia el reloj del viaje");
}

fn diferencia(a: &[Mensaje], b: &[Mensaje]) -> Vec<Mensaje> {
    let mut restantes = std::collections::BTreeMap::new();
    for m in b {
        *restantes.entry(serde_json::to_string(m).unwrap()).or_insert(0usize) += 1;
    }
    let mut salida = Vec::new();
    for m in a {
        let n = restantes.entry(serde_json::to_string(m).unwrap()).or_insert(0);
        if *n > 0 {
            *n -= 1;
        } else {
            salida.push(m.clone());
        }
    }
    salida
}
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn frontera_del_tick_conserva_reasignacion_y_declara_el_gps_en_vuelo() {
    for invertir in [false, true] {
        let c = Caso { averia: true, invertir, momento_averia: 20.0, ..Caso::default() };
        let sim = simular(c.clone());
        validar_reemplazo(&sim);
        for capacidad in [1, 64] {
            let r = ejecutar(c.clone(), capacidad, false).await;
            validar_reemplazo(&r);
            assert_eq!(r.estado, sim.estado);
            let (solo_sim, solo_tokio) = (diferencia(&sim.log, &r.log), diferencia(&r.log, &sim.log));
            for m in solo_sim.iter().chain(&solo_tokio) {
                assert!(
                    m.t == 20.0
                        && matches!(&m.evento,Evento::UnidadEn{unidad,restante_m,..}if unidad.0=="BOM-001"&&*restante_m>0.0),
                    "diferencia fuera de la frontera documentada: {m:?}"
                );
            }
            println!(
                "FRONTERA {}",
                serde_json::json!({"invertir":invertir,"capacidad":capacidad,"solo_sim":solo_sim,"solo_tokio":solo_tokio})
            );
        }
    }
}
