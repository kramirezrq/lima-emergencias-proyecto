use agente_clinicas::{Clinicas, Paciente};
use lima_contratos::*;
use pruebas_celdas_concurrentes::{
    actores::{Entrada, Sonda},
    mundo::ejecutor,
};
use std::sync::{Arc, Mutex};
async fn corrida(capacidad: usize) {
    let real = Arc::new(Mutex::new(Clinicas::con_camas(vec![
        (ClinicaId::nuevo("CLI-03"), Libres { uci: 1, emerg: 0, gen: 0 }),
        (ClinicaId::nuevo("CLI-05"), Libres { uci: 0, emerg: 0, gen: 0 }),
    ])));
    let mut ex = ejecutor(capacidad, 3.0);
    ex.registrar(Box::new(Sonda { real: real.clone(), nombre: "clinicas".into() }));
    for i in 0..8 {
        ex.registrar(Box::new(Entrada {
            nombre: format!("solicitante-{i}"),
            evento: Some(Evento::ReservaSolicitud {
                unidad: UnidadId::nuevo(&format!("AMB-{i}")),
                incidente: IncidenteId::nuevo(&format!("I-{i}")),
                especialidad: Especialidad::Uci,
                riesgo_vital: true,
            }),
        }));
    }
    let log = tokio::time::timeout(std::time::Duration::from_secs(20), ex.ejecutar()).await.unwrap().unwrap();
    let reservas: Vec<_> = log.iter().filter(|m| matches!(m.evento, Evento::CamaReservada { .. })).collect();
    assert_eq!(reservas.len(), 1);
    assert_eq!(reservas[0].origen, "clinicas");
    assert_eq!(log.iter().filter(|m| matches!(m.evento, Evento::ReservaSolicitud { .. })).count(), 8);
    let guard = real.lock().unwrap();
    let estado = guard.estado().unwrap();
    assert_eq!(estado.espera.len(), 7);
    assert_eq!(estado.red.get(&ClinicaId::nuevo("CLI-03")).unwrap().camas.libres().uci, 0);
    let ocupadas = (0..8)
        .filter(|i| {
            estado
                .libro
                .de(&Paciente {
                    unidad: UnidadId::nuevo(&format!("AMB-{i}")),
                    incidente: IncidenteId::nuevo(&format!("I-{i}")),
                })
                .is_some()
        })
        .count();
    assert_eq!(ocupadas, 1);
    println!("E9_H4 cap={capacidad} productores8 tareas9 solicitudes8 cama1 espera7");
}
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn clinicas_tarea_real_ocho_productores_no_duplican_cama() {
    for cap in [1, 64] {
        for _ in 0..5 {
            corrida(cap).await;
        }
    }
}
