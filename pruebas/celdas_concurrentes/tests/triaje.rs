use agente_triaje::{ConfiguracionTriaje, Estimacion, Triaje};
use lima_contratos::*;
use lima_simulador::Simulador;
use pruebas_celdas_concurrentes::{
    actores::{Entrada, Sonda},
    mundo::{ejecutor, medico, mundo},
};
use std::{
    collections::BTreeMap,
    sync::{Arc, Mutex},
};
fn real() -> Triaje {
    Triaje::configurado(
        ConfiguracionTriaje::nueva(
            6,
            (0..8)
                .map(|i| Estimacion {
                    id: medico(i).id,
                    costo: u64::from(i) + 1,
                    valor: u64::from(i) * 3 + 2,
                })
                .collect(),
        )
        .unwrap(),
    )
}
fn prioridades(log: &[Mensaje]) -> BTreeMap<String, (u8, u32, u32)> {
    let mut m = BTreeMap::new();
    for x in log {
        if let Evento::PrioridadIncidente { id, prioridad_base, prioridad, orden } = &x.evento {
            m.insert(id.0.clone(), (*prioridad_base, *orden, prioridad.to_bits()));
        }
    }
    m
}
fn referencia() -> BTreeMap<String, (u8, u32, u32)> {
    let (m, d) = mundo();
    let mut sim = Simulador::nuevo(&m, &d, 1.0, 2.0);
    sim.registrar(Box::new(real()));
    for i in 0..8 {
        sim.inyectar(Mensaje {
            t: 0.0,
            origen: format!("reportante-{i}"),
            evento: Evento::IncidenteReportado { incidente: medico(i) },
        });
    }
    prioridades(&sim.ejecutar().unwrap())
}
async fn corrida(capacidad: usize, esperado: &BTreeMap<String, (u8, u32, u32)>) {
    let real = Arc::new(Mutex::new(real()));
    let mut ex = ejecutor(capacidad, 2.0);
    ex.registrar(Box::new(Sonda { real: real.clone(), nombre: "triaje".into() }));
    for i in 0..8 {
        ex.registrar(Box::new(Entrada {
            nombre: format!("reportante-{i}"),
            evento: Some(Evento::IncidenteReportado { incidente: medico(i) }),
        }));
    }
    let log = tokio::time::timeout(std::time::Duration::from_secs(20), ex.ejecutar()).await.unwrap().unwrap();
    let obtenido = prioridades(&log);
    assert_eq!(obtenido.len(), 8);
    assert_eq!(&obtenido, esperado);
    let r = real.lock().unwrap();
    assert!(r.ultimo_error().is_none());
    assert!(r.cartera().unwrap().costo <= 6);
    println!(
        "E6_H4 cap={capacidad} reportantes8 prioridades8 carteraCosto={} igualSim=true",
        r.cartera().unwrap().costo
    );
}
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn triaje_aproximado_en_su_tarea_sin_perder_o_desordenar_cola() {
    let esperado = referencia();
    for cap in [1, 64] {
        for _ in 0..5 {
            corrida(cap, &esperado).await;
        }
    }
}
