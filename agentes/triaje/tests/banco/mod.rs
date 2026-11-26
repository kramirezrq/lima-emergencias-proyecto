#![allow(dead_code)]
use agente_triaje::{
    comparacion::{medir, Medicion},
    ConfiguracionTriaje, Estimacion, Triaje,
};
use lima_contratos::{Doctrina, Evento, Incidente, IncidenteId, MapaDeLima, Mensaje, NodoId, Tipo};
use lima_simulador::Simulador;
use std::collections::BTreeMap;

pub fn datos() -> (Doctrina, MapaDeLima) {
    (
        Doctrina::desde_json(include_str!("../../../../datos/doctrina.json")).unwrap(),
        MapaDeLima::desde_json(include_str!("../../../../datos/mapa_ejemplo.json")).unwrap(),
    )
}
fn azar(estado: &mut u64) -> u64 {
    *estado = estado.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
    *estado >> 32
}
pub fn casos(semilla: u64) -> (Vec<Incidente>, Vec<Estimacion>) {
    let mut estado = semilla;
    let mut incidentes = Vec::new();
    let mut estimaciones = Vec::new();
    for n in 0..40 {
        let gravedad = (1 + azar(&mut estado) % 5) as u8;
        let costo = 10 + azar(&mut estado) % 491;
        let id = IncidenteId::nuevo(&format!("I-{n:02}"));
        incidentes.push(Incidente {
            id: id.clone(),
            tipo: Tipo::Medico,
            nodo: NodoId(1),
            distrito: "Surco".into(),
            gravedad,
            nivel_emergencia: 1,
            codigo_incendio: None,
            triaje: None,
            heridos: 0,
            demanda: Default::default(),
        });
        estimaciones.push(Estimacion { id, costo, valor: u64::from(gravedad) * 100 });
    }
    (incidentes, estimaciones)
}

pub fn comparar(semilla: u64) -> (Medicion, Medicion) {
    let (doctrina, mapa) = datos();
    let (incidentes, estimaciones) = casos(semilla);
    let presupuesto = estimaciones.iter().map(|c| c.costo).sum::<u64>() / 2;
    let config = ConfiguracionTriaje::nueva(presupuesto, estimaciones.clone()).unwrap();
    let mut sim = Simulador::nuevo(&mapa, &doctrina, 1.0, 1.0);
    sim.registrar(Box::new(Triaje::configurado(config)));
    for incidente in &incidentes {
        sim.inyectar(Mensaje {
            t: 0.0,
            origen: "lote-sintetico".into(),
            evento: Evento::IncidenteReportado { incidente: incidente.clone() },
        });
    }
    let log = sim.ejecutar().unwrap();
    let mut ultimas = BTreeMap::new();
    for m in log {
        if m.origen == "triaje" {
            if let Evento::PrioridadIncidente { id, orden, .. } = m.evento {
                ultimas.insert(id, orden);
            }
        }
    }
    assert_eq!(ultimas.len(), 40, "el agente no pierde los casos caros");
    let mut orden: Vec<_> = ultimas.into_iter().collect();
    orden.sort_by_key(|(_, n)| *n);
    (
        medir(&incidentes.iter().map(|i| i.id.clone()).collect::<Vec<_>>(), &estimaciones).unwrap(),
        medir(&orden.into_iter().map(|(id, _)| id).collect::<Vec<_>>(), &estimaciones).unwrap(),
    )
}
