mod sonda;
use agente_ambulancia::Ambulancia;
use agente_clinicas::{Clinicas, Politica};
use agente_despachador::Despachador;
use lima_contratos::*;
use lima_simulador::{ComandanteSimulado, Escenario, Simulador};
pub use sonda::Historial;
use sonda::{Sonda, SondaClinicas};
use std::sync::{Arc, Mutex};
pub struct Resultado {
    pub registro: Vec<Mensaje>,
    pub historial: Historial,
    pub ambulancia: Arc<Mutex<Ambulancia>>,
    pub clinicas: Arc<Mutex<Clinicas>>,
}
/// Sólo entradas de escenario. Ningún agente de esta prueba crea una reserva o posición.
pub fn ejecutar(derivar: bool, con_clinicas: bool, inverso: bool, aprobador: bool) -> Resultado {
    let mapa = MapaDeLima::desde_json(include_str!("../../../datos/mapa_ejemplo.json")).unwrap();
    let doctrina = Doctrina::desde_json(include_str!("../../../datos/doctrina.json")).unwrap();
    let escenario: Escenario =
        serde_json::from_str(include_str!("../escenarios/ambulancia_clinicas_reales.json")).unwrap();
    assert!(
        escenario.entradas.iter().all(|m| matches!(m.evento, Evento::IncidenteReportado { .. })),
        "el banco no inyecta reservas, órdenes, camas ni posiciones"
    );
    let clinicas = Arc::new(Mutex::new(crear_clinicas(&escenario, derivar)));
    let historial = Arc::new(Mutex::new(vec![]));
    let ambulancia = Arc::new(Mutex::new(Ambulancia::desde_unidad(&escenario.unidades[0])));
    let mut agentes: Vec<Box<dyn Agente>> = vec![
        Box::new(Sonda(ambulancia.clone())),
        Box::new(Ambulancia::desde_unidad(&escenario.unidades[1])),
        Box::new(Despachador::nuevo(escenario.unidades.clone()).unwrap()),
    ];
    if con_clinicas {
        agentes.push(Box::new(SondaClinicas { real: clinicas.clone(), historial: historial.clone() }));
    }
    if aprobador {
        agentes.push(Box::new(ComandanteSimulado));
    }
    if inverso {
        agentes.reverse();
    }
    let registro = simular(&mapa, &doctrina, escenario, agentes);
    for m in &registro {
        println!("{}", serde_json::to_string(m).unwrap());
    }
    println!("HISTORIAL {}", serde_json::to_string(&*historial.lock().unwrap()).unwrap());
    Resultado { registro, historial, ambulancia, clinicas }
}

fn crear_clinicas(escenario: &Escenario, derivar: bool) -> Clinicas {
    let configs = escenario
        .clinicas
        .iter()
        .map(|c| {
            let mut camas = c.libres;
            if c.id == "CLI-03" && !derivar {
                camas.uci = 1;
            }
            (ClinicaId::nuevo(&c.id), camas)
        })
        .collect();
    let politica = Politica {
        retencion_s: 600.0,
        llegada_s: 1800.0,
        estancia_uci_s: 30.0,
        estancia_emerg_s: 30.0,
        estancia_gen_s: 30.0,
    };
    Clinicas::con_camas(configs).con_politica(politica)
}

fn simular(
    mapa: &MapaDeLima,
    doctrina: &Doctrina,
    escenario: Escenario,
    agentes: Vec<Box<dyn Agente>>,
) -> Vec<Mensaje> {
    let mut sim = Simulador::nuevo(mapa, doctrina, escenario.tick_s, escenario.duracion_s);
    for a in agentes {
        sim.registrar(a);
    }
    for m in escenario.entradas {
        sim.inyectar(m);
    }
    sim.ejecutar().unwrap()
}
